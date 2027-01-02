use super::fft::{SpectrumAnalyzer, FFT_SIZE};
use super::AudioFrame;
use std::mem::size_of;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{implement, Interface, IUnknown, HRESULT, PROPVARIANT};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Impl,
    IAudioCaptureClient, IAudioClient, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: usize = 2;
const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 3;
const VT_BLOB: u16 = 65;

/// Binary-compatible `VT_BLOB` `PROPVARIANT` layout on x64 Windows (24 bytes).
#[repr(C)]
struct BlobPropVariant {
    vt: u16,
    r1: u16,
    r2: u16,
    r3: u16,
    cb: u32,
    data: *const u8,
}

/// RAII wrapper around a Win32 event `HANDLE` shared safely between `try_open` and the OS
/// audio activation callback so timeouts never cause use-after-close on a recycled handle.
struct OwnedEvent(HANDLE);

unsafe impl Send for OwnedEvent {}
unsafe impl Sync for OwnedEvent {}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_invalid() {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct ActivateHandler {
    done: Arc<OwnedEvent>,
}

impl IActivateAudioInterfaceCompletionHandler_Impl for ActivateHandler_Impl {
    fn ActivateCompleted(
        &self,
        _activateoperation: Option<&IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        unsafe {
            let _ = SetEvent(self.done.0);
        }
        Ok(())
    }
}

/// Shared-mode WASAPI per-process loopback client (music app only) feeding live Float32 samples into `SpectrumAnalyzer`.
pub(super) struct LoopbackAnalyzer {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    target_pid: u32,
    sample_evt: HANDLE,
    channels: usize,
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
            let _ = CloseHandle(self.sample_evt);
        }
    }
}

impl LoopbackAnalyzer {
    /// Opens a per-process loopback stream capturing ONLY audio produced by `target_pid` and its child tree.
    /// Returns `None` on Windows builds without `VAD\Process_Loopback` or if activation fails,
    /// allowing the caller to fall back strictly to per-session peak meters (never device-wide loopback).
    pub(super) fn try_open(target_pid: u32) -> Option<Self> {
        if target_pid == 0 {
            return None;
        }
        unsafe {
            let params = AUDIOCLIENT_ACTIVATION_PARAMS {
                ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
                Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                    ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                        TargetProcessId: target_pid,
                        ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                    },
                },
            };
            let pv = BlobPropVariant {
                vt: VT_BLOB,
                r1: 0,
                r2: 0,
                r3: 0,
                cb: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                data: &params as *const _ as *const u8,
            };

            let done = Arc::new(OwnedEvent(CreateEventW(None, true, false, None).ok()?));
            let handler: IActivateAudioInterfaceCompletionHandler =
                ActivateHandler { done: done.clone() }.into();

            let op = ActivateAudioInterfaceAsync(
                VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
                &IAudioClient::IID,
                Some(&pv as *const BlobPropVariant as *const PROPVARIANT),
                &handler,
            )
            .ok()?;

            let signaled = WaitForSingleObject(done.0, 2000) == WAIT_OBJECT_0;
            if !signaled {
                return None;
            }

            let mut hr = HRESULT(0);
            let mut unk: Option<IUnknown> = None;
            op.GetActivateResult(&mut hr, &mut unk).ok()?;
            hr.ok().ok()?;
            let client: IAudioClient = unk?.cast().ok()?;

            let wfx = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_IEEE_FLOAT_TAG,
                nChannels: CHANNELS as u16,
                nSamplesPerSec: SAMPLE_RATE,
                nAvgBytesPerSec: SAMPLE_RATE * (CHANNELS as u32 * 4),
                nBlockAlign: (CHANNELS as u16) * 4,
                wBitsPerSample: 32,
                cbSize: 0,
            };

            // 60ms shared-mode process loopback buffer (600_000 in 100ns units)
            client
                .Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK
                        | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                        | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
                    600_000,
                    0,
                    &wfx,
                    None,
                )
                .ok()?;

            let sample_evt = CreateEventW(None, false, false, None).ok()?;
            if client.SetEventHandle(sample_evt).is_err() {
                let _ = CloseHandle(sample_evt);
                return None;
            }

            let capture: IAudioCaptureClient = match client.GetService() {
                Ok(c) => c,
                Err(_) => {
                    let _ = CloseHandle(sample_evt);
                    return None;
                }
            };
            if client.Start().is_err() {
                let _ = CloseHandle(sample_evt);
                return None;
            }

            Some(Self {
                client,
                capture,
                target_pid,
                sample_evt,
                channels: CHANNELS,
                ring: [0.0; FFT_SIZE],
                ring_pos: 0,
                analyzer: SpectrumAnalyzer::new(SAMPLE_RATE),
                last_packet: Instant::now(),
                last_peak_l: 0.0,
                last_peak_r: 0.0,
            })
        }
    }

    #[inline]
    pub(super) fn target_pid(&self) -> u32 {
        self.target_pid
    }

    /// Drains all available WASAPI loopback packets and runs the FFT & beat analyzer.
    /// Returns `Err(())` if the stream was invalidated and needs re-opening.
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
        let slice = std::slice::from_raw_parts(data as *const f32, frames * ch);
        for f in 0..frames {
            let base = f * ch;
            let raw_l = slice[base];
            let l = if raw_l.is_finite() {
                raw_l.clamp(-1.5, 1.5)
            } else {
                0.0
            };
            let r = if ch >= 2 {
                let raw_r = slice[base + 1];
                if raw_r.is_finite() {
                    raw_r.clamp(-1.5, 1.5)
                } else {
                    0.0
                }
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

#[cfg(test)]
mod tests {
    use super::BlobPropVariant;
    use std::mem::{offset_of, size_of};

    #[test]
    fn blob_propvariant_layout_matches_windows_abi() {
        assert_eq!(offset_of!(BlobPropVariant, vt), 0);
        assert_eq!(offset_of!(BlobPropVariant, cb), 8);
        assert_eq!(offset_of!(BlobPropVariant, data), 16);
        assert_eq!(size_of::<BlobPropVariant>(), 24);
    }
}
