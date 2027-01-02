mod fft;
mod loopback;

use fft::NUM_BANDS;
use loopback::LoopbackAnalyzer;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{Interface, GUID, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AudioState {
    pub available: bool,
    pub volume: f32,
    pub muted: bool,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            available: false,
            volume: 1.0,
            muted: false,
        }
    }
}

/// Snapshot of live audio analysis consumed each VSync frame by the UI renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioFrame {
    pub bands: [f32; NUM_BANDS],
    pub bass: f32,
    pub treble: f32,
    pub beat: f32,
    pub peak_l: f32,
    pub peak_r: f32,
    pub has_fft: bool,
    pub has_meter: bool,
}

/// Lock-free spectrum & peak buffer shared between the WASAPI worker and the VSync UI renderer.
pub struct AudioSpectrum {
    bands: [AtomicU32; NUM_BANDS],
    bass: AtomicU32,
    treble: AtomicU32,
    beat: AtomicU32,
    left: AtomicU32,
    right: AtomicU32,
    has_fft: AtomicBool,
    has_meter: AtomicBool,
    enabled: AtomicBool,
    playing: AtomicBool,
}

impl AudioSpectrum {
    pub fn new() -> Self {
        Self {
            bands: std::array::from_fn(|_| AtomicU32::new(0.0f32.to_bits())),
            bass: AtomicU32::new(0.0f32.to_bits()),
            treble: AtomicU32::new(0.0f32.to_bits()),
            beat: AtomicU32::new(0.0f32.to_bits()),
            left: AtomicU32::new(0.0f32.to_bits()),
            right: AtomicU32::new(0.0f32.to_bits()),
            has_fft: AtomicBool::new(false),
            has_meter: AtomicBool::new(false),
            enabled: AtomicBool::new(false),
            playing: AtomicBool::new(false),
        }
    }

    #[inline]
    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            self.clear();
        }
    }

    #[inline]
    pub fn set_playing(&self, on: bool) {
        self.playing.store(on, Ordering::Relaxed);
        if !on {
            self.clear();
        }
    }

    #[inline]
    pub fn is_active_capture(&self) -> bool {
        self.enabled.load(Ordering::Relaxed) && self.playing.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn clear(&self) {
        for b in &self.bands {
            b.store(0.0f32.to_bits(), Ordering::Relaxed);
        }
        self.bass.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.treble.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.beat.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.left.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.right.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.has_fft.store(false, Ordering::Relaxed);
        self.has_meter.store(false, Ordering::Relaxed);
    }

    #[inline]
    pub fn store(&self, frame: &AudioFrame) {
        for (dst, &src) in self.bands.iter().zip(frame.bands.iter()) {
            dst.store(src.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
        self.bass
            .store(frame.bass.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.treble
            .store(frame.treble.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.beat
            .store(frame.beat.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.left
            .store(frame.peak_l.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.right
            .store(frame.peak_r.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.has_fft.store(frame.has_fft, Ordering::Relaxed);
        self.has_meter.store(frame.has_meter, Ordering::Relaxed);
    }

    #[inline]
    pub fn read(&self) -> AudioFrame {
        let mut bands = [0.0f32; NUM_BANDS];
        for (dst, src) in bands.iter_mut().zip(self.bands.iter()) {
            *dst = f32::from_bits(src.load(Ordering::Relaxed));
        }
        AudioFrame {
            bands,
            bass: f32::from_bits(self.bass.load(Ordering::Relaxed)),
            treble: f32::from_bits(self.treble.load(Ordering::Relaxed)),
            beat: f32::from_bits(self.beat.load(Ordering::Relaxed)),
            peak_l: f32::from_bits(self.left.load(Ordering::Relaxed)),
            peak_r: f32::from_bits(self.right.load(Ordering::Relaxed)),
            has_fft: self.has_fft.load(Ordering::Relaxed),
            has_meter: self.has_meter.load(Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone)]
pub enum AudioCommand {
    SetVolume(f32),
    ToggleMute,
    Wake,
}

pub struct SpotifyAudioController {
    tx: Sender<AudioCommand>,
    spectrum: Arc<AudioSpectrum>,
}

struct SpotifySession {
    pid: u32,
    vol: ISimpleAudioVolume,
    meter: Option<IAudioMeterInformation>,
    priority: u8,
}

impl SpotifyAudioController {
    pub fn start<F>(on_update: F) -> Self
    where
        F: Fn(AudioState) + Send + 'static,
    {
        let (tx, rx): (Sender<AudioCommand>, Receiver<AudioCommand>) = mpsc::channel();
        let spectrum = Arc::new(AudioSpectrum::new());
        let spec_worker = spectrum.clone();

        thread::spawn(move || {
            struct ComGuard(bool);
            impl Drop for ComGuard {
                fn drop(&mut self) {
                    if self.0 {
                        unsafe { CoUninitialize() };
                    }
                }
            }
            let _com = ComGuard(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() });

            let mut last_state: Option<AudioState> = None;
            let mut cached_sessions: Vec<SpotifySession> = Vec::new();
            let mut pid_prio_cache: HashMap<u32, Option<u8>> = HashMap::new();
            let mut last_scan: Option<Instant> = None;
            let mut last_vol_check: Option<Instant> = None;
            let mut loopback: Option<LoopbackAnalyzer> = None;
            let mut last_loopback_retry: Option<Instant> = None;

            loop {
                let want_capture = spec_worker.is_active_capture();
                let wait = if want_capture {
                    Duration::from_millis(26)
                } else {
                    Duration::from_millis(500)
                };

                let mut got_vol_cmd = false;
                match rx.recv_timeout(wait) {
                    Ok(cmd) => {
                        let mut pending: Vec<AudioCommand> = Vec::new();
                        if !matches!(cmd, AudioCommand::Wake) {
                            pending.push(cmd);
                        }
                        while let Ok(next_cmd) = rx.try_recv() {
                            if matches!(next_cmd, AudioCommand::Wake) {
                                continue;
                            }
                            if let (
                                Some(AudioCommand::SetVolume(_)),
                                AudioCommand::SetVolume(_),
                            ) = (pending.last_mut(), &next_cmd)
                            {
                                if let Some(last) = pending.last_mut() {
                                    *last = next_cmd;
                                }
                            } else {
                                pending.push(next_cmd);
                            }
                        }
                        if !pending.is_empty() {
                            got_vol_cmd = true;
                            cached_sessions = find_spotify_sessions(&mut pid_prio_cache);
                            last_scan = Some(Instant::now());
                            for c in pending {
                                apply_audio_command(&cached_sessions, c);
                            }
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                let now = Instant::now();
                let should_rescan = !got_vol_cmd
                    && (cached_sessions.is_empty()
                        || last_scan
                            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(3000)));
                if should_rescan {
                    cached_sessions = find_spotify_sessions(&mut pid_prio_cache);
                    last_scan = Some(now);
                }

                // Live per-process spectrum analysis ONLY when Reactive is enabled AND music is playing
                if spec_worker.is_active_capture() {
                    let target_pid = cached_sessions.first().map(|s| s.pid);
                    if let Some(lb) = loopback.as_ref() {
                        if Some(lb.target_pid()) != target_pid {
                            loopback = None;
                        }
                    }

                    if loopback.is_none()
                        && last_loopback_retry
                            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(1500))
                    {
                        if let Some(pid) = target_pid {
                            last_loopback_retry = Some(now);
                            loopback = LoopbackAnalyzer::try_open(pid);
                        }
                    }

                    let mut published = false;
                    if let Some(lb) = loopback.as_mut() {
                        match lb.poll() {
                            Ok(frame) => {
                                spec_worker.store(&frame);
                                published = true;
                            }
                            Err(()) => {
                                loopback = None;
                            }
                        }
                    }

                    if !published {
                        let (pl, pr, meter_ok) = sample_spotify_peaks(&cached_sessions);
                        spec_worker.store(&AudioFrame {
                            peak_l: pl,
                            peak_r: pr,
                            has_fft: false,
                            has_meter: meter_ok,
                            ..AudioFrame::default()
                        });
                    }
                } else {
                    if loopback.is_some() {
                        loopback = None;
                    }
                    if !spec_worker.is_enabled() {
                        spec_worker.clear();
                    }
                }

                // Check volume/mute state every ~450ms or immediately after a command
                if got_vol_cmd
                    || last_vol_check
                        .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(450))
                {
                    last_vol_check = Some(now);
                    let state = read_state_from_sessions(&cached_sessions);
                    let changed = match &last_state {
                        None => true,
                        Some(prev) => {
                            prev.available != state.available
                                || prev.muted != state.muted
                                || (prev.volume - state.volume).abs() >= 0.005
                        }
                    };
                    if changed {
                        last_state = Some(state.clone());
                        on_update(state);
                    }
                }
            }
        });

        Self { tx, spectrum }
    }

    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.tx.send(cmd);
    }

    #[inline]
    pub fn audio_frame(&self) -> AudioFrame {
        self.spectrum.read()
    }

    #[inline]
    pub fn set_reactive_enabled(&self, enabled: bool) {
        let was_active = self.spectrum.is_active_capture();
        self.spectrum.set_enabled(enabled);
        if self.spectrum.is_active_capture() != was_active {
            let _ = self.tx.send(AudioCommand::Wake);
        }
    }

    #[inline]
    pub fn set_playing(&self, playing: bool) {
        let was_active = self.spectrum.is_active_capture();
        self.spectrum.set_playing(playing);
        if self.spectrum.is_active_capture() != was_active {
            let _ = self.tx.send(AudioCommand::Wake);
        }
    }
}

fn find_spotify_sessions(pid_cache: &mut HashMap<u32, Option<u8>>) -> Vec<SpotifySession> {
    let mut results = Vec::new();
    let mut seen_pids: Vec<u32> = Vec::new();
    unsafe {
        let Ok(enumerator) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return results;
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
            return results;
        };
        let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return results;
        };
        let Ok(sessions) = manager.GetSessionEnumerator() else {
            return results;
        };
        let Ok(count) = sessions.GetCount() else {
            return results;
        };

        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = ctrl2.GetProcessId() else {
                continue;
            };
            if pid == 0 {
                continue;
            }
            seen_pids.push(pid);
            let Some(base_prio) = *pid_cache
                .entry(pid)
                .or_insert_with(|| music_process_priority(pid))
            else {
                continue;
            };
            let active = ctrl
                .GetState()
                .map(|s| s == AudioSessionStateActive)
                .unwrap_or(false);
            if base_prio == 1 && !active {
                continue;
            }
            // Active audio sessions (e.g. YouTube in browser) ALWAYS outrank inactive idle sessions
            let priority = (if active { 10 } else { 0 }) + base_prio;
            if let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() {
                let meter = ctrl.cast::<IAudioMeterInformation>().ok();
                results.push(SpotifySession {
                    pid,
                    vol,
                    meter,
                    priority,
                });
            }
        }
    }
    // Prune closed process PIDs so cache never grows or collides with recycled PIDs
    pid_cache.retain(|pid, _| seen_pids.contains(pid));
    results.sort_by_key(|a| std::cmp::Reverse(a.priority));
    results
}

fn top_tier_sessions(sessions: &[SpotifySession]) -> impl Iterator<Item = &SpotifySession> {
    let top_prio = sessions.first().map(|s| s.priority);
    sessions
        .iter()
        .filter(move |s| Some(s.priority) == top_prio)
}

fn sample_spotify_peaks(sessions: &[SpotifySession]) -> (f32, f32, bool) {
    let mut max_l = 0.0f32;
    let mut max_r = 0.0f32;
    let mut any_meter = false;

    for s in top_tier_sessions(sessions) {
        let Some(meter) = &s.meter else { continue };
        unsafe {
            let mut ch = [0.0f32; 2];
            if meter.GetChannelsPeakValues(&mut ch).is_ok() {
                max_l = max_l.max(ch[0]);
                max_r = max_r.max(ch[1]);
                any_meter = true;
            } else if let Ok(p) = meter.GetPeakValue() {
                max_l = max_l.max(p);
                max_r = max_r.max(p);
                any_meter = true;
            }
        }
    }

    (max_l.clamp(0.0, 1.0), max_r.clamp(0.0, 1.0), any_meter)
}

fn read_state_from_sessions(sessions: &[SpotifySession]) -> AudioState {
    let Some(target) = sessions.first() else {
        return AudioState::default();
    };

    unsafe {
        let volume = target.vol.GetMasterVolume().unwrap_or(1.0).clamp(0.0, 1.0);
        let muted = target.vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
        AudioState {
            available: true,
            volume,
            muted,
        }
    }
}

fn apply_audio_command(sessions: &[SpotifySession], cmd: AudioCommand) {
    let Some(primary) = sessions.first() else {
        return;
    };

    match cmd {
        AudioCommand::SetVolume(vol) => {
            let clamped = vol.clamp(0.0, 1.0);
            for s in top_tier_sessions(sessions) {
                unsafe {
                    let _ = s.vol.SetMasterVolume(clamped, &GUID::zeroed());
                    if clamped > 0.0 {
                        let _ = s.vol.SetMute(false, &GUID::zeroed());
                    }
                }
            }
        }
        AudioCommand::ToggleMute => {
            let next_mute = unsafe {
                !primary
                    .vol
                    .GetMute()
                    .map(|b| b.as_bool())
                    .unwrap_or(false)
            };
            for s in top_tier_sessions(sessions) {
                unsafe {
                    let _ = s.vol.SetMute(next_mute, &GUID::zeroed());
                }
            }
        }
        AudioCommand::Wake => {}
    }
}

fn music_process_priority(pid: u32) -> Option<u8> {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return None;
        };
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);

        if !ok || len == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        let exe = path.rsplit('\\').next().unwrap_or(path.as_str());

        if exe == "spotify.exe"
            || exe.contains("youtube")
            || exe.contains("ytmusic")
            || exe.contains("pear")
            || exe.contains("tidal")
            || exe.contains("applemusic")
            || exe == "foobar2000.exe"
            || exe == "musicbee.exe"
            || exe == "vlc.exe"
        {
            return Some(2);
        }

        if exe == "chrome.exe"
            || exe == "msedge.exe"
            || exe == "brave.exe"
            || exe == "firefox.exe"
            || exe == "opera.exe"
            || exe == "vivaldi.exe"
            || exe == "arc.exe"
            || exe == "zen.exe"
        {
            return Some(1);
        }

        None
    }
}
