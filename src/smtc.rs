use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::PCWSTR;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession, GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Seconds between Windows FILETIME epoch (1601-01-01) and Unix epoch (1970-01-01).
const WINDOWS_TO_UNIX_EPOCH_SECS: u64 = 11_644_473_600;
/// Hold the current track briefly while browsers (e.g. YouTube Music web) drop/reset SMTC between songs.
const IDLE_GRACE: Duration = Duration::from_millis(3200);
/// Keep polling the thumbnail briefly after a track change so delayed web artwork updates apply.
const ART_REFRESH_WINDOW: Duration = Duration::from_millis(2400);

#[derive(Debug, Clone, PartialEq)]
pub struct MediaState {
    pub connected: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub status: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub track_key: String,
    /// Raw encoded image bytes (JPEG/PNG/WebP) shared via Arc (O(1) clone across polls) and decoded natively by WIC when track changes.
    pub artwork_bytes: Option<Arc<[u8]>>,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            connected: false,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            playing: false,
            status: "idle".to_string(),
            position_ms: 0,
            duration_ms: 0,
            track_key: String::new(),
            artwork_bytes: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Prev,
    SeekMs(u64),
    OpenSpotify,
}

pub struct SmtcController {
    tx: Sender<MediaCommand>,
}

impl SmtcController {
    pub fn start<F>(on_update: F) -> Self
    where
        F: Fn(MediaState) + Send + 'static,
    {
        let (tx, rx): (Sender<MediaCommand>, Receiver<MediaCommand>) = mpsc::channel();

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

            let mut manager: Option<GlobalSystemMediaTransportControlsSessionManager> = None;
            let mut cached_track_key = String::new();
            let mut cached_artwork: Option<Arc<[u8]>> = None;
            let mut artwork_rev: u64 = 0;
            let mut last_emitted_art_rev: u64 = 0;
            let mut art_refresh_until: Option<Instant> = None;
            let mut art_pending_clear = false;
            let mut idle_since: Option<Instant> = None;
            let mut last_playing_app_id: Option<(String, Instant)> = None;
            let mut last_state: Option<MediaState> = None;

            loop {
                if manager.is_none() {
                    manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                        .ok()
                        .and_then(|op| op.get().ok());
                }

                let now = Instant::now();
                let art_fast = art_refresh_until.is_some_and(|until| now < until);
                let timeout = if art_fast {
                    Duration::from_millis(75)
                } else if idle_since.is_some() {
                    Duration::from_millis(160)
                } else {
                    Duration::from_millis(320)
                };

                match rx.recv_timeout(timeout) {
                    Ok(cmd) => {
                        let sticky_id = last_playing_app_id
                            .as_ref()
                            .and_then(|(id, ts)| (ts.elapsed() < IDLE_GRACE).then_some(id.as_str()));
                        let mut skip_cmd = matches!(cmd, MediaCommand::Next | MediaCommand::Prev);
                        handle_command(&manager, cmd, sticky_id);
                        while let Ok(more) = rx.try_recv() {
                            skip_cmd |= matches!(more, MediaCommand::Next | MediaCommand::Prev);
                            handle_command(&manager, more, sticky_id);
                        }
                        if skip_cmd {
                            art_refresh_until = Some(Instant::now() + ART_REFRESH_WINDOW);
                        }
                        thread::sleep(Duration::from_millis(35));
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                // Recover SMTC manager if Explorer/RPC disconnected
                if let Some(m) = &manager {
                    if m.GetSessions().is_err() {
                        manager = None;
                    }
                }

                let sticky_id = last_playing_app_id
                    .as_ref()
                    .and_then(|(id, ts)| (ts.elapsed() < IDLE_GRACE).then_some(id.as_str()));

                let (state, app_id) = poll_spotify_state(
                    manager.as_ref(),
                    sticky_id,
                    &mut cached_track_key,
                    &mut cached_artwork,
                    &mut artwork_rev,
                    &mut art_refresh_until,
                    &mut art_pending_clear,
                );

                if state.playing && !state.title.trim().is_empty() {
                    if let Some(id) = app_id {
                        last_playing_app_id = Some((id, Instant::now()));
                    }
                }

                let is_populated = state.connected
                    && !state.title.trim().is_empty()
                    && state.status != "changing";
                let had_populated = last_state
                    .as_ref()
                    .is_some_and(|prev| prev.connected && !prev.title.trim().is_empty());

                if !is_populated && had_populated {
                    let since = *idle_since.get_or_insert_with(Instant::now);
                    if since.elapsed() < IDLE_GRACE {
                        continue;
                    }
                    idle_since = None;
                    art_refresh_until = None;
                    art_pending_clear = false;
                    cached_track_key.clear();
                    cached_artwork = None;
                    artwork_rev = artwork_rev.wrapping_add(1);
                    let idle = MediaState::default();
                    last_state = Some(idle.clone());
                    last_emitted_art_rev = artwork_rev;
                    on_update(idle);
                    continue;
                }

                idle_since = None;
                if art_refresh_until.is_some_and(|until| Instant::now() >= until) {
                    art_refresh_until = None;
                }

                let should_emit = match &last_state {
                    None => true,
                    Some(prev) => {
                        prev.connected != state.connected
                            || prev.track_key != state.track_key
                            || prev.status != state.status
                            || prev.duration_ms != state.duration_ms
                            || last_emitted_art_rev != artwork_rev
                            || prev.artwork_bytes.is_some() != state.artwork_bytes.is_some()
                            || (state.playing
                                && prev.position_ms.abs_diff(state.position_ms) >= 450)
                            || (!state.playing && prev.position_ms != state.position_ms)
                    }
                };

                if should_emit {
                    last_state = Some(state.clone());
                    last_emitted_art_rev = artwork_rev;
                    on_update(state);
                }
            }
        });

        Self { tx }
    }

    pub fn send(&self, cmd: MediaCommand) {
        let _ = self.tx.send(cmd);
    }
}

fn session_priority(
    session: &GlobalSystemMediaTransportControlsSession,
    sticky_app_id: Option<&str>,
) -> Option<(u8, String)> {
    let id = session
        .SourceAppUserModelId()
        .ok()?
        .to_string_lossy()
        .to_lowercase();
    let playing = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        == Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);

    let is_dedicated = id.contains("spotify")
        || id.contains("youtube")
        || id.contains("ytmusic")
        || id.contains("ytm")
        || id.contains("cinhimbnkkaeohfgghhklpknlkffjgod")
        || id.contains("pear");

    let mut prio: u8 = if is_dedicated {
        Some(if playing { 4 } else { 2 })
    } else {
        let is_browser = id.contains("chrome")
            || id.contains("msedge")
            || id.contains("brave")
            || id.contains("firefox")
            || id.contains("opera")
            || id.contains("vivaldi")
            || id.contains("arc")
            || id.contains("zen")
            || id.contains("waterfox")
            || id.contains("librewolf");

        if is_browser {
            Some(if playing { 3 } else { 1 })
        } else {
            None
        }
    }?;

    if !playing && sticky_app_id.is_some_and(|s| s == id) {
        prio = prio.saturating_add(2);
    }

    Some((prio, id))
}

fn find_spotify_session(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    sticky_app_id: Option<&str>,
) -> Option<(GlobalSystemMediaTransportControlsSession, String)> {
    let mut best: Option<(u8, GlobalSystemMediaTransportControlsSession, String)> = None;

    if let Ok(sessions) = manager.GetSessions() {
        if let Ok(count) = sessions.Size() {
            for i in 0..count {
                if let Ok(session) = sessions.GetAt(i) {
                    if let Some((prio, id)) = session_priority(&session, sticky_app_id) {
                        if best.as_ref().map(|(p, _, _)| prio > *p).unwrap_or(true) {
                            best = Some((prio, session, id));
                        }
                    }
                }
            }
        }
    }

    if let Some((_, s, id)) = best {
        return Some((s, id));
    }

    if let Ok(current) = manager.GetCurrentSession() {
        if let Some((_, id)) = session_priority(&current, sticky_app_id) {
            return Some((current, id));
        }
    }
    None
}

fn handle_command(
    manager: &Option<GlobalSystemMediaTransportControlsSessionManager>,
    cmd: MediaCommand,
    sticky_app_id: Option<&str>,
) {
    if let MediaCommand::OpenSpotify = cmd {
        open_spotify_app();
        return;
    }

    let Some(mgr) = manager else { return };
    let Some((session, _)) = find_spotify_session(mgr, sticky_app_id) else {
        return;
    };

    match cmd {
        MediaCommand::PlayPause => {
            if let Ok(op) = session.TryTogglePlayPauseAsync() {
                let _ = op.get();
            }
        }
        MediaCommand::Next => {
            if let Ok(op) = session.TrySkipNextAsync() {
                let _ = op.get();
            }
        }
        MediaCommand::Prev => {
            if let Ok(op) = session.TrySkipPreviousAsync() {
                let _ = op.get();
            }
        }
        MediaCommand::SeekMs(ms) => {
            let ticks = (ms as i64).saturating_mul(10_000);
            if let Ok(op) = session.TryChangePlaybackPositionAsync(ticks) {
                let _ = op.get();
            }
        }
        MediaCommand::OpenSpotify => {}
    }
}

fn poll_spotify_state(
    manager: Option<&GlobalSystemMediaTransportControlsSessionManager>,
    sticky_app_id: Option<&str>,
    cached_track_key: &mut String,
    cached_artwork: &mut Option<Arc<[u8]>>,
    artwork_rev: &mut u64,
    art_refresh_until: &mut Option<Instant>,
    art_pending_clear: &mut bool,
) -> (MediaState, Option<String>) {
    let Some(mgr) = manager else {
        return (MediaState::default(), None);
    };
    let Some((session, app_id)) = find_spotify_session(mgr, sticky_app_id) else {
        return (MediaState::default(), None);
    };

    let status_enum = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok());

    let (status, playing) = match status_enum {
        Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing) => ("playing", true),
        Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Paused) => ("paused", false),
        Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Stopped) => {
            ("stopped", false)
        }
        Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Changing) => {
            ("changing", false)
        }
        _ => ("idle", false),
    };

    let props = session
        .TryGetMediaPropertiesAsync()
        .ok()
        .and_then(|op| op.get().ok());

    let (title, artist, album) = match &props {
        Some(p) => (
            p.Title().map(|s| s.to_string_lossy()).unwrap_or_default(),
            p.Artist().map(|s| s.to_string_lossy()).unwrap_or_default(),
            p.AlbumTitle()
                .map(|s| s.to_string_lossy())
                .unwrap_or_default(),
        ),
        None => (String::new(), String::new(), String::new()),
    };

    let has_title = !title.trim().is_empty();
    let track_key = format!("{}|{}|{}", title, artist, album);
    let now = Instant::now();
    let track_changed = has_title && track_key != *cached_track_key;

    if track_changed {
        *art_refresh_until = Some(now + ART_REFRESH_WINDOW);
        *art_pending_clear = true;
    }

    let window_done = art_refresh_until.is_none_or(|until| now >= until);
    let need_art_read = has_title
        && (track_changed
            || art_refresh_until.is_some_and(|until| now < until)
            || *art_pending_clear);

    if need_art_read {
        if let Some(p) = &props {
            let art = read_thumbnail(p);
            match art {
                Some(bytes) => {
                    if cached_artwork.as_deref() != Some(bytes.as_slice()) {
                        *cached_artwork = Some(Arc::from(bytes));
                        *artwork_rev = artwork_rev.wrapping_add(1);
                        *art_pending_clear = false;
                        // New cover arrived: stop fast-polling immediately
                        *art_refresh_until = None;
                    } else if *art_pending_clear && window_done {
                        *art_pending_clear = false;
                    }
                }
                None => {
                    if *art_pending_clear && window_done {
                        *cached_artwork = None;
                        *artwork_rev = artwork_rev.wrapping_add(1);
                        *art_pending_clear = false;
                    }
                }
            }
        } else if *art_pending_clear && window_done {
            *cached_artwork = None;
            *artwork_rev = artwork_rev.wrapping_add(1);
            *art_pending_clear = false;
        }
    }

    if has_title {
        *cached_track_key = track_key.clone();
    }

    let (position_ms, duration_ms) = read_timeline(&session, playing);

    (
        MediaState {
            connected: has_title || playing || status == "paused",
            title,
            artist,
            album,
            playing,
            status: status.to_string(),
            position_ms,
            duration_ms,
            track_key,
            artwork_bytes: cached_artwork.clone(),
        },
        Some(app_id),
    )
}

fn read_timeline(
    session: &GlobalSystemMediaTransportControlsSession,
    is_playing: bool,
) -> (u64, u64) {
    let Ok(timeline) = session.GetTimelineProperties() else {
        return (0, 0);
    };

    let start_ticks = timeline.StartTime().map(|t| t.Duration).unwrap_or(0).max(0);
    let end_ticks = timeline.EndTime().map(|t| t.Duration).unwrap_or(0).max(0);
    let pos_ticks = timeline.Position().map(|t| t.Duration).unwrap_or(0).max(0);

    let duration_ms = ((end_ticks - start_ticks).max(0) / 10_000) as u64;
    let mut position_ms = ((pos_ticks - start_ticks).max(0) / 10_000) as u64;

    if is_playing {
        if let Ok(last_updated) = timeline.LastUpdatedTime() {
            if last_updated.UniversalTime > 0 {
                if let Ok(now_unix) = SystemTime::now().duration_since(UNIX_EPOCH) {
                    let now_ft_ticks = ((now_unix.as_secs() + WINDOWS_TO_UNIX_EPOCH_SECS) as i64)
                        .saturating_mul(10_000_000)
                        .saturating_add((now_unix.subsec_nanos() / 100) as i64);
                    let elapsed_ticks = now_ft_ticks.saturating_sub(last_updated.UniversalTime);
                    if elapsed_ticks > 0 && elapsed_ticks < 3_600 * 10_000_000 {
                        position_ms = position_ms.saturating_add((elapsed_ticks / 10_000) as u64);
                    }
                }
            }
        }
    }

    if duration_ms > 0 {
        position_ms = position_ms.min(duration_ms);
    }

    (position_ms, duration_ms)
}

fn read_thumbnail(
    props: &GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 4 * 1024 * 1024 {
        return None;
    }

    let total = size as usize;
    let mut bytes = Vec::with_capacity(total);
    let buffer = Buffer::Create(size as u32).ok()?;
    while bytes.len() < total {
        let remaining = (total - bytes.len()) as u32;
        let read_buf = stream
            .ReadAsync(&buffer, remaining, InputStreamOptions::None)
            .ok()?
            .get()
            .ok()?;
        let reader = DataReader::FromBuffer(&read_buf).ok()?;
        let len = reader.UnconsumedBufferLength().ok()? as usize;
        if len == 0 {
            break;
        }
        let start = bytes.len();
        bytes.resize(start + len, 0);
        reader.ReadBytes(&mut bytes[start..]).ok()?;
    }
    if bytes.is_empty() {
        return None;
    }
    Some(bytes)
}

fn open_spotify_app() {
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    let uri: Vec<u16> = "spotify:\0".encode_utf16().collect();
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(uri.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}
