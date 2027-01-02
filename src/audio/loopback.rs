use super::fft::{SpectrumAnalyzer, FFT_SIZE};
use super::AudioFrame;
use std::time::{Duration, Instant};
use windows::core::GUID;
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVE_FORMAT_PCM,
};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;

// KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: 00000003-0000-0010-8000-00aa00389b71
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: GUID =
    GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
// KSDATAFORMAT_SUBTYPE_PCM: 00000001-0000-0010-8000-00aa00389b71
const KSDATAFORMAT_SUBTYPE_PCM: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);

#[derive(Clone, Copy)]
enum SampleFmt {
    Float32,
    Pcm16,
    Pcm24,
    Pcm32,
}

/// Shared-mode WASAPI render loopback client feeding live audio samples into `SpectrumAnalyzer`.
pub(super) struct LoopbackAnalyzer {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    device_id: String,
    channels: usize,
    fmt: SampleFmt,
    ring: [f32; FFT_SIZE],
    ring_pos: usize,
    analyzer: SpectrumAnalyzer,
    last_packet: Instant,
    last_peak_l: f32,
    last_peak_r: f32,
}

impl Drop for LoopbackAnalyzer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

impl LoopbackAnalyzer {
    pub(super) fn try_open() -> Option<Self> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .ok()?;
            let device_id = get_device_id(&device).unwrap_or_default();

            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).ok()?;
            let mix_ptr = client.GetMixFormat().ok()?;
            let parsed = parse_wave_format(mix_ptr);

            // 60ms shared-mode loopback buffer (600_000 in 100ns units)
            let init_res = client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                600_000,
                0,
                mix_ptr,
                None,
            );
            CoTaskMemFree(Some(mix_ptr as *const _));

            init_res.ok()?;
            let (sample_rate, channels, fmt) = parsed?;
            let capture: IAudioCaptureClient = client.GetService().ok()?;
            client.Start().ok()?;

            Some(Self {
                client,
                capture,
                device_id,
                channels,
                fmt,
                ring: [0.0; FFT_SIZE],
                ring_pos: 0,
                analyzer: SpectrumAnalyzer::new(sample_rate),
                last_packet: Instant::now(),
                last_peak_l: 0.0,
                last_peak_r: 0.0,
            })
        }
    }

    pub(super) fn device_matches_default(&self) -> bool {
        if self.device_id.is_empty() {
            return true;
        }
        unsafe {
            let Ok(enumerator) =
                CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return true;
            };
            let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
                return false;
            };
            get_device_id(&device).as_deref() == Some(self.device_id.as_str())
        }
    }

    /// Drains all available WASAPI loopback packets and runs the FFT & beat analyzer.
    /// Returns `Err(())` if the audio device was invalidated and needs re-opening.
    pub(super) fn poll(&mut self) -> Result<AudioFrame, ()> {
        let mut got_audio = false;
        let mut max_l = 0.0f32;
        let mut max_r = 0.0f32;
        let mut silent_packets = true;

        unsafe {
            loop {
                let packet_frames = self.capture.GetNextPacketSize().map_err(|_| ())?;
                if packet_frames == 0 {
                    break;
                }
                let mut data_ptr: *mut u8 = std::ptr::null_mut();
                let mut num_frames: u32 = 0;
                let mut flags: u32 = 0;
                self.capture
                    .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                    .map_err(|_| ())?;

                let frames = num_frames as usize;
                let is_silent =
                    (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data_ptr.is_null();

                if frames > 0 {
                    got_audio = true;
                    if is_silent {
                        for _ in 0..frames {
                            self.ring[self.ring_pos] = 0.0;
                            self.ring_pos = (self.ring_pos + 1) & (FFT_SIZE - 1);
                        }
                    } else {
                        silent_packets = false;
                        self.ingest_frames(data_ptr, frames, &mut max_l, &mut max_r);
                    }
                }

                let _ = self.capture.ReleaseBuffer(num_frames);
            }
        }

        if got_audio && !silent_packets {
            self.last_packet = Instant::now();
            self.last_peak_l = max_l;
            self.last_peak_r = max_r;
        } else if self.last_packet.elapsed() > Duration::from_millis(85) {
            // WASAPI loopback emits no packets during total silence: decay ring cleanly to 0
            for s in &mut self.ring {
                *s *= 0.65;
            }
            self.last_peak_l *= 0.72;
            self.last_peak_r *= 0.72;
        } else {
            self.last_peak_l *= 0.88;
            self.last_peak_r *= 0.88;
        }

        Ok(self
            .analyzer
            .analyze_ring(&self.ring, self.ring_pos, self.last_peak_l, self.last_peak_r))
    }

    unsafe fn ingest_frames(
        &mut self,
        data: *const u8,
        frames: usize,
        max_l: &mut f32,
        max_r: &mut f32,
    ) {
        let ch = self.channels.max(1);
        match self.fmt {
            SampleFmt::Float32 => {
                let slice = std::slice::from_raw_parts(data as *const f32, frames * ch);
                for f in 0..frames {
                    let base = f * ch;
                    let raw_l = slice[base];
                    let l = if raw_l.is_finite() { raw_l.clamp(-1.5, 1.5) } else { 0.0 };
                    let r = if ch >= 2 {
                        let raw_r = slice[base + 1];
                        if raw_r.is_finite() { raw_r.clamp(-1.5, 1.5) } else { 0.0 }
                    } else {
                        l
                    };
                    *max_l = max_l.max(l.abs());
                    *max_r = max_r.max(r.abs());
                    self.ring[self.ring_pos] = (l + r) * 0.5;
                    self.ring_pos = (self.ring_pos + 1) & (FFT_SIZE - 1);
                }
            }
            SampleFmt::Pcm16 => {
                let slice = std::slice::from_raw_parts(data as *const i16, frames * ch);
                const INV: f32 = 1.0 / 32768.0;
                for f in 0..frames {
                    let base = f * ch;
                    let l = slice[base] as f32 * INV;
                    let r = if ch >= 2 {
                        slice[base + 1] as f32 * INV
                    } else {
                        l
                    };
                    *max_l = max_l.max(l.abs());
                    *max_r = max_r.max(r.abs());
                    self.ring[self.ring_pos] = (l + r) * 0.5;
                    self.ring_pos = (self.ring_pos + 1) & (FFT_SIZE - 1);
                }
            }
            SampleFmt::Pcm24 => {
                let bytes = std::slice::from_raw_parts(data, frames * ch * 3);
                const INV: f32 = 1.0 / 8_388_608.0;
                for f in 0..frames {
                    let base = f * ch * 3;
                    let l = read_i24(&bytes[base..base + 3]) as f32 * INV;
                    let r = if ch >= 2 {
                        read_i24(&bytes[base + 3..base + 6]) as f32 * INV
                    } else {
                        l
                    };
                    *max_l = max_l.max(l.abs());
                    *max_r = max_r.max(r.abs());
                    self.ring[self.ring_pos] = (l + r) * 0.5;
                    self.ring_pos = (self.ring_pos + 1) & (FFT_SIZE - 1);
                }
            }
            SampleFmt::Pcm32 => {
                let slice = std::slice::from_raw_parts(data as *const i32, frames * ch);
                const INV: f32 = 1.0 / 2_147_483_648.0;
                for f in 0..frames {
                    let base = f * ch;
                    let l = slice[base] as f32 * INV;
                    let r = if ch >= 2 {
                        slice[base + 1] as f32 * INV
                    } else {
                        l
                    };
                    *max_l = max_l.max(l.abs());
                    *max_r = max_r.max(r.abs());
                    self.ring[self.ring_pos] = (l + r) * 0.5;
                    self.ring_pos = (self.ring_pos + 1) & (FFT_SIZE - 1);
                }
            }
        }
    }
}

#[inline]
fn read_i24(b: &[u8]) -> i32 {
    let raw = (b[0] as i32) | ((b[1] as i32) << 8) | ((b[2] as i32) << 16);
    if raw & 0x0080_0000 != 0 {
        raw | !0x00FF_FFFF
    } else {
        raw
    }
}

unsafe fn get_device_id(device: &IMMDevice) -> Option<String> {
    let pwstr = device.GetId().ok()?;
    let s = pwstr.to_string().ok();
    CoTaskMemFree(Some(pwstr.0 as *const _));
    s
}

unsafe fn parse_wave_format(ptr: *const WAVEFORMATEX) -> Option<(u32, usize, SampleFmt)> {
    if ptr.is_null() {
        return None;
    }
    let wf = std::ptr::read_unaligned(ptr);
    let sr = wf.nSamplesPerSec;
    let ch = wf.nChannels as usize;
    let bits = wf.wBitsPerSample;
    let tag = wf.wFormatTag;

    if sr == 0 || ch == 0 {
        return None;
    }

    let fmt = if tag == WAVE_FORMAT_IEEE_FLOAT_TAG && bits == 32 {
        SampleFmt::Float32
    } else if tag as u32 == WAVE_FORMAT_PCM {
        match bits {
            16 => SampleFmt::Pcm16,
            24 => SampleFmt::Pcm24,
            32 => SampleFmt::Pcm32,
            _ => return None,
        }
    } else if tag == WAVE_FORMAT_EXTENSIBLE_TAG {
        let ext = std::ptr::read_unaligned(ptr as *const WAVEFORMATEXTENSIBLE);
        let sub = ext.SubFormat;
        if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT && bits == 32 {
            SampleFmt::Float32
        } else if sub == KSDATAFORMAT_SUBTYPE_PCM {
            match bits {
                16 => SampleFmt::Pcm16,
                24 => SampleFmt::Pcm24,
                32 => SampleFmt::Pcm32,
                _ => return None,
            }
        } else {
            return None;
        }
    } else {
        return None;
    };

    Some((sr, ch, fmt))
}
