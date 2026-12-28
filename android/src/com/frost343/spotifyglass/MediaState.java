package com.frost343.spotifyglass;

import android.graphics.Bitmap;
import android.os.SystemClock;

public class MediaState {
    public final boolean connected;
    public final String title;
    public final String artist;
    public final boolean playing;
    public final long positionMs;
    public final long durationMs;
    public final long syncTimeMs;
    public final String trackKey;
    public final Bitmap artwork;
    public final int accent1;
    public final int accent2;

    public MediaState(
            boolean connected,
            String title,
            String artist,
            boolean playing,
            long positionMs,
            long durationMs,
            long syncTimeMs,
            String trackKey,
            Bitmap artwork,
            int accent1,
            int accent2
    ) {
        this.connected = connected;
        this.title = title != null ? title : "";
        this.artist = artist != null ? artist : "";
        this.playing = playing;
        this.positionMs = Math.max(0L, positionMs);
        this.durationMs = Math.max(0L, durationMs);
        this.syncTimeMs = syncTimeMs;
        this.trackKey = trackKey != null ? trackKey : "";
        this.artwork = artwork;
        this.accent1 = accent1;
        this.accent2 = accent2;
    }

    public static MediaState idle() {
        return new MediaState(
                false,
                "",
                "",
                false,
                0L,
                0L,
                SystemClock.elapsedRealtime(),
                "",
                null,
                ColorExtractor.DEFAULT_ACCENT1,
                ColorExtractor.DEFAULT_ACCENT2
        );
    }

    public long extrapolatedPositionMs() {
        long pos = positionMs;
        if (connected && playing) {
            long elapsed = SystemClock.elapsedRealtime() - syncTimeMs;
            if (elapsed > 0L) {
                pos += elapsed;
            }
        }
        if (durationMs > 0L) {
            return Math.min(pos, durationMs);
        }
        return pos;
    }
}
