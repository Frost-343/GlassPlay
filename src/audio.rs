use serde::Serialize;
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
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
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

/// Lock-free stereo peak meter shared between the WASAPI thread and the VSync UI renderer.
pub struct AudioPeaks {
    left: AtomicU32,
    right: AtomicU32,
    active: AtomicBool,
    enabled: AtomicBool,
}

impl AudioPeaks {
    pub fn new() -> Self {
        Self {
            left: AtomicU32::new(0.0f32.to_bits()),
            right: AtomicU32::new(0.0f32.to_bits()),
            active: AtomicBool::new(false),
            enabled: AtomicBool::new(false),
        }
    }

    #[inline]
    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            self.active.store(false, Ordering::Relaxed);
        }
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn store(&self, l: f32, r: f32, active: bool) {
        self.left.store(l.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.right.store(r.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.active.store(active, Ordering::Relaxed);
    }

    #[inline]
    pub fn read(&self) -> (f32, f32, bool) {
        let l = f32::from_bits(self.left.load(Ordering::Relaxed));
        let r = f32::from_bits(self.right.load(Ordering::Relaxed));
        let a = self.active.load(Ordering::Relaxed);
        (l, r, a)
    }
}

#[derive(Debug, Clone)]
pub enum AudioCommand {
    SetVolume(f32),
    ToggleMute,
}

pub struct SpotifyAudioController {
    tx: Sender<AudioCommand>,
    peaks: Arc<AudioPeaks>,
}

struct SpotifySession {
    vol: ISimpleAudioVolume,
    meter: Option<IAudioMeterInformation>,
    active: bool,
    priority: u8,
}

impl SpotifyAudioController {
    pub fn start<F>(on_update: F) -> Self
    where
        F: Fn(AudioState) + Send + 'static,
    {
        let (tx, rx): (Sender<AudioCommand>, Receiver<AudioCommand>) = mpsc::channel();
        let peaks = Arc::new(AudioPeaks::new());
        let peaks_worker = peaks.clone();

        thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }

            let mut last_state: Option<AudioState> = None;
            let mut cached_sessions: Vec<SpotifySession> = Vec::new();
            let mut last_scan = Instant::now() - Duration::from_secs(5);
            let mut last_vol_check = Instant::now() - Duration::from_secs(5);

            loop {
                let reactive_on = peaks_worker.is_enabled();
                let has_meter = reactive_on
                    && cached_sessions
                        .iter()
                        .any(|s| s.active && s.meter.is_some());
                let wait = if has_meter {
                    Duration::from_millis(16)
                } else {
                    Duration::from_millis(600)
                };

                let mut got_cmd = false;
                match rx.recv_timeout(wait) {
                    Ok(mut cmd) => {
                        got_cmd = true;
                        while let Ok(next_cmd) = rx.try_recv() {
                            match (&cmd, &next_cmd) {
                                (AudioCommand::SetVolume(_), AudioCommand::SetVolume(_)) => {
                                    cmd = next_cmd;
                                }
                                _ => {
                                    apply_audio_command(cmd);
                                    cmd = next_cmd;
                                }
                            }
                        }
                        apply_audio_command(cmd);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                let now = Instant::now();
                let should_rescan = got_cmd
                    || cached_sessions.is_empty()
                    || now.duration_since(last_scan) >= Duration::from_millis(3000);
                if should_rescan {
                    cached_sessions = find_spotify_sessions();
                    last_scan = now;
                }

                // Sample live stereo audio peaks only when audio-reactive mode is enabled
                if peaks_worker.is_enabled() {
                    let (pl, pr, meter_ok) = sample_spotify_peaks(&cached_sessions);
                    peaks_worker.store(pl, pr, meter_ok);
                } else {
                    peaks_worker.store(0.0, 0.0, false);
                }

                // Check volume/mute state every ~450ms or immediately after a command
                if got_cmd || now.duration_since(last_vol_check) >= Duration::from_millis(450) {
                    last_vol_check = now;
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

        Self { tx, peaks }
    }

    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.tx.send(cmd);
    }

    #[inline]
    pub fn peaks(&self) -> (f32, f32, bool) {
        self.peaks.read()
    }

    #[inline]
    pub fn set_reactive_enabled(&self, enabled: bool) {
        self.peaks.set_enabled(enabled);
    }
}

fn find_spotify_sessions() -> Vec<SpotifySession> {
    let mut results = Vec::new();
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
            let Some(base_prio) = music_process_priority(pid) else {
                continue;
            };
            let active = ctrl
                .GetState()
                .map(|s| s == AudioSessionStateActive)
                .unwrap_or(false);
            // Only pick browser audio sessions when they are actively playing audio
            if base_prio == 1 && !active {
                continue;
            }
            let priority = base_prio * 2 + if active { 1 } else { 0 };
            if let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() {
                let meter = ctrl.cast::<IAudioMeterInformation>().ok();
                results.push(SpotifySession {
                    vol,
                    meter,
                    active,
                    priority,
                });
            }
        }
    }
    results.sort_by(|a, b| b.priority.cmp(&a.priority));
    results
}

fn sample_spotify_peaks(sessions: &[SpotifySession]) -> (f32, f32, bool) {
    let mut max_l = 0.0f32;
    let mut max_r = 0.0f32;
    let mut any_meter = false;

    for s in sessions {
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
    if sessions.is_empty() {
        return AudioState::default();
    }

    let target = sessions
        .iter()
        .find(|s| s.active)
        .unwrap_or(&sessions[0]);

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

fn apply_audio_command(cmd: AudioCommand) {
    let sessions = find_spotify_sessions();
    if sessions.is_empty() {
        return;
    }

    match cmd {
        AudioCommand::SetVolume(vol) => {
            let clamped = vol.clamp(0.0, 1.0);
            for s in &sessions {
                unsafe {
                    let _ = s.vol.SetMasterVolume(clamped, &GUID::zeroed());
                    if clamped > 0.0 {
                        let _ = s.vol.SetMute(false, &GUID::zeroed());
                    }
                }
            }
        }
        AudioCommand::ToggleMute => {
            let currently_muted = sessions
                .iter()
                .find(|s| s.active)
                .unwrap_or(&sessions[0]);
            let next_mute = unsafe {
                !currently_muted
                    .vol
                    .GetMute()
                    .map(|b| b.as_bool())
                    .unwrap_or(false)
            };
            for s in &sessions {
                unsafe {
                    let _ = s.vol.SetMute(next_mute, &GUID::zeroed());
                }
            }
        }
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
