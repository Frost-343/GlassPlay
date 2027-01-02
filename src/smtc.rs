use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::{Interface, PCWSTR};
use windows::Foundation::{EventRegistrationToken, TypedEventHandler};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession, GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus, MediaPropertiesChangedEventArgs,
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
/// Fast-poll window immediately after track changes or SMTC MediaPropertiesChanged push events.
const ART_FAST_WINDOW: Duration = Duration::from_millis(2200);
/// Extended window to catch delayed or two-stage (placeholder -> real) cover-art pushes.
const ART_REFRESH_WINDOW: Duration = Duration::from_millis(8000);
/// Extra verification window after new cover bytes arrive so placeholders/out-of-order skips get replaced.
const ART_POST_ARRIVAL_VERIFY: Duration = Duration::from_millis(2500);
/// Grace period before clearing a previous track's cover when the new track's thumbnail is still `None`.
const ART_STALE_CLEAR_GRACE: Duration = Duration::from_millis(1200);
/// Fast retry cadence whenever a connected track still has no thumbnail bytes.
const ART_MISSING_RETRY_INTERVAL: Duration = Duration::from_millis(500);
/// Periodic safety-net verification while playing (catches silent stream replacements without SMTC events).
const ART_PERIODIC_CHECK_INTERVAL: Duration = Duration::from_millis(2000);
const MAX_THUMB_BYTES: usize = 4 * 1024 * 1024;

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
    RefreshArtwork,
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
        let tx_events = tx.clone();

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
            let mut subscribed: Option<(
                usize,
                GlobalSystemMediaTransportControlsSession,
                EventRegistrationToken,
            )> = None;
            let props_event_dirty = Arc::new(AtomicBool::new(false));
            let mut cached_track_key = String::new();
            let mut cached_artwork: Option<Arc<[u8]>> = None;
            let mut artwork_rev: u64 = 0;
            let mut last_emitted_art_rev: u64 = 0;
            let mut art_fast_until: Option<Instant> = None;
            let mut art_refresh_until: Option<Instant> = None;
            let mut art_stale_clear_at: Option<Instant> = None;
            let mut last_art_read: Option<Instant> = None;
            let mut art_pending_clear = false;
            let mut idle_since: Option<Instant> = None;
            let mut last_playing_app_id: Option<(String, Instant)> = None;
            let mut last_state: Option<MediaState> = None;

            loop {
                if manager.is_none() {
                    if let Some((_, old_s, tok)) = subscribed.take() {
                        let _ = old_s.RemoveMediaPropertiesChanged(tok);
                    }
                    manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                        .ok()
                        .and_then(|op| op.get().ok());
                }

                let now = Instant::now();
                let art_fast = art_fast_until.is_some_and(|until| now < until);
                let timeout = if art_fast {
                    Duration::from_millis(85)
                } else if idle_since.is_some() {
                    Duration::from_millis(160)
                } else {
                    Duration::from_millis(320)
                };

                let mut force_art = props_event_dirty.swap(false, Ordering::AcqRel);
                match rx.recv_timeout(timeout) {
                    Ok(cmd) => {
                        let sticky_id = last_playing_app_id
                            .as_ref()
                            .and_then(|(id, ts)| (ts.elapsed() < IDLE_GRACE).then_some(id.as_str()));
                        let mut skip_cmd = matches!(cmd, MediaCommand::Next | MediaCommand::Prev);
                        force_art |= matches!(cmd, MediaCommand::RefreshArtwork);
                        handle_command(&manager, cmd, sticky_id);
                        while let Ok(more) = rx.try_recv() {
                            skip_cmd |= matches!(more, MediaCommand::Next | MediaCommand::Prev);
                            force_art |= matches!(more, MediaCommand::RefreshArtwork);
                            handle_command(&manager, more, sticky_id);
                        }
                        if skip_cmd || force_art {
                            let t = Instant::now();
                            art_fast_until = Some(t + ART_FAST_WINDOW);
                            art_refresh_until = Some(t + ART_REFRESH_WINDOW);
                            last_art_read = None;
                        }
                        if !force_art || skip_cmd {
                            thread::sleep(Duration::from_millis(35));
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                if props_event_dirty.swap(false, Ordering::AcqRel) {
                    force_art = true;
                    let t = Instant::now();
                    art_fast_until = Some(t + ART_FAST_WINDOW);
                    art_refresh_until = Some(t + ART_REFRESH_WINDOW);
                    last_art_read = None;
                }

                // Recover SMTC manager if Explorer/RPC disconnected
                if let Some(m) = &manager {
                    if m.GetSessions().is_err() {
                        if let Some((_, old_s, tok)) = subscribed.take() {
                            let _ = old_s.RemoveMediaPropertiesChanged(tok);
                        }
                        manager = None;
                    }
                }

                let sticky_id = last_playing_app_id
                    .as_ref()
                    .and_then(|(id, ts)| (ts.elapsed() < IDLE_GRACE).then_some(id.as_str()));

                let (state, app_id, active_session) = poll_spotify_state(
                    manager.as_ref(),
                    sticky_id,
                    force_art,
                    &mut cached_track_key,
                    &mut cached_artwork,
                    &mut artwork_rev,
                    &mut art_fast_until,
                    &mut art_refresh_until,
                    &mut art_stale_clear_at,
                    &mut last_art_read,
                    &mut art_pending_clear,
                );

                // Subscribe to SMTC MediaPropertiesChanged on the active session so delayed
                // cover downloads wake us immediately instead of waiting on blind polls.
                if let Some(sess) = active_session {
                    let raw_ptr = sess.as_raw() as usize;
                    let same = subscribed.as_ref().is_some_and(|(p, _, _)| *p == raw_ptr);
                    if !same {
                        if let Some((_, old_s, tok)) = subscribed.take() {
                            let _ = old_s.RemoveMediaPropertiesChanged(tok);
                        }
                        let dirty_flag = props_event_dirty.clone();
                        let tx_cb = tx_events.clone();
                        let handler = TypedEventHandler::<
                            GlobalSystemMediaTransportControlsSession,
                            MediaPropertiesChangedEventArgs,
                        >::new(move |_s, _args| {
                            dirty_flag.store(true, Ordering::Release);
                            let _ = tx_cb.send(MediaCommand::RefreshArtwork);
                            Ok(())
                        });
                        if let Ok(tok) = sess.MediaPropertiesChanged(&handler) {
                            subscribed = Some((raw_ptr, sess, tok));
                        }
                    }
                } else if let Some((_, old_s, tok)) = subscribed.take() {
                    let _ = old_s.RemoveMediaPropertiesChanged(tok);
                }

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
                    art_fast_until = None;
                    art_refresh_until = None;
                    art_stale_clear_at = None;
                    last_art_read = None;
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
                let now_post = Instant::now();
                if art_fast_until.is_some_and(|until| now_post >= until) {
                    art_fast_until = None;
                }
                if art_refresh_until.is_some_and(|until| now_post >= until) {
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
            if let Some((_, old_s, tok)) = subscribed.take() {
                let _ = old_s.RemoveMediaPropertiesChanged(tok);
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
        MediaCommand::OpenSpotify | MediaCommand::RefreshArtwork => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn poll_spotify_state(
    manager: Option<&GlobalSystemMediaTransportControlsSessionManager>,
    sticky_app_id: Option<&str>,
    force_art: bool,
    cached_track_key: &mut String,
    cached_artwork: &mut Option<Arc<[u8]>>,
    artwork_rev: &mut u64,
    art_fast_until: &mut Option<Instant>,
    art_refresh_until: &mut Option<Instant>,
    art_stale_clear_at: &mut Option<Instant>,
    last_art_read: &mut Option<Instant>,
    art_pending_clear: &mut bool,
) -> (
    MediaState,
    Option<String>,
    Option<GlobalSystemMediaTransportControlsSession>,
) {
    let Some(mgr) = manager else {
        return (MediaState::default(), None, None);
    };
    let Some((session, app_id)) = find_spotify_session(mgr, sticky_app_id) else {
        return (MediaState::default(), None, None);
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
        *art_fast_until = Some(now + ART_FAST_WINDOW);
        *art_refresh_until = Some(now + ART_REFRESH_WINDOW);
        *art_stale_clear_at = Some(now + ART_STALE_CLEAR_GRACE);
        *last_art_read = None;
        *art_pending_clear = true;
    }

    let stale_grace_done = art_stale_clear_at.is_none_or(|until| now >= until);
    let window_done = art_refresh_until.is_none_or(|until| now >= until);
    let missing_retry_due = cached_artwork.is_none()
        && last_art_read.is_none_or(|t| now.duration_since(t) >= ART_MISSING_RETRY_INTERVAL);
    let periodic_verify_due = playing
        && last_art_read.is_none_or(|t| now.duration_since(t) >= ART_PERIODIC_CHECK_INTERVAL);
    let need_art_read = has_title
        && (force_art
            || track_changed
            || art_refresh_until.is_some_and(|until| now < until)
            || *art_pending_clear
            || missing_retry_due
            || periodic_verify_due);

    if need_art_read {
        *last_art_read = Some(now);
        if let Some(p) = &props {
            let art = read_thumbnail(p);
            match art {
                Some(bytes) => {
                    if cached_artwork.as_deref() != Some(bytes.as_slice()) {
                        *cached_artwork = Some(Arc::from(bytes));
                        *artwork_rev = artwork_rev.wrapping_add(1);
                        *art_pending_clear = false;
                        *art_stale_clear_at = None;
                        // Keep a brief post-arrival verification window so two-stage placeholders
                        // or out-of-order covers during fast skips get replaced by the real cover.
                        *art_fast_until = Some(now + Duration::from_millis(450));
                        let verify_until = now + ART_POST_ARRIVAL_VERIFY;
                        *art_refresh_until = Some(
                            art_refresh_until
                                .map(|prev| prev.max(verify_until))
                                .unwrap_or(verify_until),
                        );
                    } else if *art_pending_clear && window_done {
                        *art_pending_clear = false;
                        *art_stale_clear_at = None;
                    }
                }
                None => {
                    if *art_pending_clear && stale_grace_done {
                        if cached_artwork.is_some() {
                            *cached_artwork = None;
                            *artwork_rev = artwork_rev.wrapping_add(1);
                        }
                        *art_pending_clear = false;
                        *art_stale_clear_at = None;
                    }
                }
            }
        } else if *art_pending_clear && stale_grace_done {
            if cached_artwork.is_some() {
                *cached_artwork = None;
                *artwork_rev = artwork_rev.wrapping_add(1);
            }
            *art_pending_clear = false;
            *art_stale_clear_at = None;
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
        Some(session),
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
    // Reset stream position to 0 in case the media player reuses a shared stream cursor
    let _ = stream.Seek(0);
    let reported_size = stream.Size().unwrap_or(0) as usize;
    if reported_size > MAX_THUMB_BYTES {
        return None;
    }

    let target_cap = if reported_size > 0 {
        reported_size
    } else {
        64 * 1024
    };
    let mut bytes = Vec::with_capacity(target_cap);
    let chunk_size: u32 = 65_536;
    let buffer = Buffer::Create(chunk_size).ok()?;
    loop {
        if bytes.len() >= MAX_THUMB_BYTES {
            break;
        }
        let to_read = if reported_size > 0 {
            let rem = reported_size.saturating_sub(bytes.len());
            if rem == 0 {
                break;
            }
            (rem as u32).min(chunk_size)
        } else {
            chunk_size.min((MAX_THUMB_BYTES - bytes.len()) as u32)
        };
        let read_buf = stream
            .ReadAsync(&buffer, to_read, InputStreamOptions::Partial)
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
    if bytes.is_empty() || (reported_size > 0 && bytes.len() < reported_size) {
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
