package com.frost343.spotifyglass.media;

import android.app.Notification;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.Icon;
import android.media.MediaMetadata;
import android.net.Uri;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

import java.io.InputStream;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

/**
 * Multi-level metadata & artwork extraction across MediaMetadata bitmaps, URIs,
 * active MediaStyle notifications, and per-package artwork cache.
 */
public final class MediaArtExtractor {
    private static final class NotifArtEntry {
        final Bitmap art;
        final String title;

        NotifArtEntry(Bitmap art, String title) {
            this.art = art;
            this.title = title != null ? title : "";
        }
    }

    private static final Map<String, NotifArtEntry> notifArtByPkg = new HashMap<>();

    private MediaArtExtractor() {}

    public static boolean isMediaNotification(StatusBarNotification sbn) {
        if (sbn == null) return false;
        Notification n = sbn.getNotification();
        if (n == null) return false;
        if (Notification.CATEGORY_TRANSPORT.equals(n.category)) return true;
        if (n.extras != null) {
            if (n.extras.containsKey(Notification.EXTRA_MEDIA_SESSION)) return true;
            String tmpl = n.extras.getString(Notification.EXTRA_TEMPLATE);
            if (tmpl != null && tmpl.contains("MediaStyle")) return true;
        }
        return false;
    }

    public static void cacheArtFromNotification(Context ctx, StatusBarNotification sbn) {
        if (sbn == null || sbn.getPackageName() == null) return;
        Bitmap fromNotif = extractArtFromNotification(ctx, sbn);
        if (fromNotif != null) {
            String notifTitle = extractTitleFromNotification(sbn);
            notifArtByPkg.put(sbn.getPackageName(), new NotifArtEntry(fromNotif, notifTitle));
        }
    }

    public static boolean clearCachedArt(String pkg) {
        if (pkg == null) return false;
        return notifArtByPkg.remove(pkg) != null;
    }

    public static boolean hasCachedArt(String pkg) {
        return pkg != null && notifArtByPkg.containsKey(pkg);
    }

    public static String extractTitleFromMetadata(MediaMetadata meta) {
        if (meta == null) return "";
        String t = safeStr(meta.getString(MediaMetadata.METADATA_KEY_TITLE)).trim();
        if (t.isEmpty()) {
            t = safeStr(meta.getString(MediaMetadata.METADATA_KEY_DISPLAY_TITLE)).trim();
        }
        return t;
    }

    public static String extractArtistFromMetadata(MediaMetadata meta) {
        if (meta == null) return "";
        String[] keys = new String[]{
                MediaMetadata.METADATA_KEY_ARTIST,
                MediaMetadata.METADATA_KEY_ALBUM_ARTIST,
                MediaMetadata.METADATA_KEY_DISPLAY_SUBTITLE,
                MediaMetadata.METADATA_KEY_AUTHOR,
                MediaMetadata.METADATA_KEY_WRITER
        };
        for (String key : keys) {
            String val = cleanArtist(meta.getString(key));
            if (!val.isEmpty()) return val;
        }
        return "";
    }

    public static String cleanArtist(String raw) {
        if (raw == null) return "";
        String trimmed = raw.trim();
        if (trimmed.isEmpty()) return "";
        String lower = trimmed.toLowerCase(Locale.ROOT);
        if (lower.equals("<unknown>") || lower.equals("unknown")
                || lower.equals("unknown artist") || lower.equals("artista desconocido")) {
            return "";
        }
        return trimmed;
    }

    public static String findNotificationText(NotificationListenerService svc, String pkg, boolean wantTitle) {
        if (svc == null || pkg == null || pkg.isEmpty()) return "";
        try {
            StatusBarNotification[] active = svc.getActiveNotifications();
            if (active == null) return "";
            StatusBarNotification chosen = null;
            for (StatusBarNotification sbn : active) {
                if (sbn == null || !pkg.equals(sbn.getPackageName())) continue;
                if (isMediaNotification(sbn)) {
                    chosen = sbn;
                    break;
                }
                if (chosen == null && sbn.isOngoing() && PlayerRegistry.isDedicatedMusicPackage(pkg)) {
                    chosen = sbn;
                }
            }
            if (chosen == null || chosen.getNotification() == null || chosen.getNotification().extras == null) {
                return "";
            }
            if (wantTitle) {
                CharSequence cs = chosen.getNotification().extras.getCharSequence(Notification.EXTRA_TITLE);
                return cs != null ? cs.toString().trim() : "";
            } else {
                CharSequence cs = chosen.getNotification().extras.getCharSequence(Notification.EXTRA_TEXT);
                if (cs == null || cs.toString().trim().isEmpty()) {
                    cs = chosen.getNotification().extras.getCharSequence(Notification.EXTRA_SUB_TEXT);
                }
                return cs != null ? cs.toString().trim() : "";
            }
        } catch (Throwable ignored) {
            return "";
        }
    }

    public static Bitmap extractScaledArt(
            Context ctx,
            NotificationListenerService svc,
            MediaMetadata meta,
            String activePkg,
            String currentTitle
    ) {
        // 1. Direct inline Bitmap from MediaMetadata
        if (meta != null) {
            Bitmap raw = meta.getBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART);
            if (raw == null) raw = meta.getBitmap(MediaMetadata.METADATA_KEY_ART);
            if (raw == null) raw = meta.getBitmap(MediaMetadata.METADATA_KEY_DISPLAY_ICON);
            Bitmap scaled = scaleToTarget(raw);
            if (scaled != null) return scaled;

            // 2. Content/File/Resource URI from MediaMetadata
            String[] uriKeys = new String[]{
                    MediaMetadata.METADATA_KEY_ALBUM_ART_URI,
                    MediaMetadata.METADATA_KEY_ART_URI,
                    MediaMetadata.METADATA_KEY_DISPLAY_ICON_URI
            };
            if (ctx != null) {
                for (String key : uriKeys) {
                    String u = meta.getString(key);
                    if (u != null && (u.startsWith("content://")
                            || u.startsWith("file://")
                            || u.startsWith("android.resource://"))) {
                        Bitmap loaded = loadScaledFromUri(ctx, Uri.parse(u));
                        if (loaded != null) return loaded;
                    }
                }
            }
        }

        // 3. Active media notification large icon for the CURRENT active package
        if (svc != null && activePkg != null && !activePkg.isEmpty()) {
            try {
                StatusBarNotification[] active = svc.getActiveNotifications();
                if (active != null) {
                    StatusBarNotification fallbackOngoing = null;
                    for (StatusBarNotification sbn : active) {
                        if (sbn == null || !activePkg.equals(sbn.getPackageName())) continue;
                        if (isMediaNotification(sbn)) {
                            Bitmap fromNotif = extractArtFromNotification(ctx, sbn);
                            if (fromNotif != null) {
                                String nt = extractTitleFromNotification(sbn);
                                notifArtByPkg.put(activePkg, new NotifArtEntry(fromNotif, nt));
                                return fromNotif;
                            }
                        } else if (sbn.isOngoing() && fallbackOngoing == null) {
                            fallbackOngoing = sbn;
                        }
                    }
                    if (fallbackOngoing != null) {
                        Bitmap fromNotif = extractArtFromNotification(ctx, fallbackOngoing);
                        if (fromNotif != null) {
                            String nt = extractTitleFromNotification(fallbackOngoing);
                            notifArtByPkg.put(activePkg, new NotifArtEntry(fromNotif, nt));
                            return fromNotif;
                        }
                    }
                }
            } catch (Throwable ignored) {}
        }

        // 4. Per-package cached notification art (only if matching track title)
        if (activePkg != null && !activePkg.isEmpty()) {
            NotifArtEntry entry = notifArtByPkg.get(activePkg);
            if (entry != null && entry.art != null && !entry.art.isRecycled()) {
                if (entry.title.isEmpty() || currentTitle == null || currentTitle.isEmpty()
                        || entry.title.equals(currentTitle)) {
                    return entry.art;
                }
            }
        }
        return null;
    }

    private static Bitmap extractArtFromNotification(Context ctx, StatusBarNotification sbn) {
        if (sbn == null) return null;
        Notification n = sbn.getNotification();
        if (n == null) return null;
        try {
            Icon largeIcon = n.getLargeIcon();
            if (largeIcon != null && ctx != null) {
                Drawable d = largeIcon.loadDrawable(ctx);
                if (d instanceof BitmapDrawable) {
                    Bitmap scaled = scaleToTarget(((BitmapDrawable) d).getBitmap());
                    if (scaled != null) return scaled;
                } else if (d != null) {
                    Bitmap b = Bitmap.createBitmap(96, 96, Bitmap.Config.ARGB_8888);
                    Canvas cv = new Canvas(b);
                    d.setBounds(0, 0, 96, 96);
                    d.draw(cv);
                    return b;
                }
            }
        } catch (Throwable ignored) {}
        try {
            if (n.extras != null) {
                Object obj = n.extras.get(Notification.EXTRA_LARGE_ICON);
                if (obj instanceof Bitmap) {
                    Bitmap scaled = scaleToTarget((Bitmap) obj);
                    if (scaled != null) return scaled;
                }
                Object pic = n.extras.get(Notification.EXTRA_PICTURE);
                if (pic instanceof Bitmap) {
                    return scaleToTarget((Bitmap) pic);
                }
            }
        } catch (Throwable ignored) {}
        return null;
    }

    private static String extractTitleFromNotification(StatusBarNotification sbn) {
        if (sbn == null || sbn.getNotification() == null || sbn.getNotification().extras == null) {
            return "";
        }
        CharSequence cs = sbn.getNotification().extras.getCharSequence(Notification.EXTRA_TITLE);
        return cs != null ? cs.toString().trim() : "";
    }

    private static Bitmap loadScaledFromUri(Context ctx, Uri uri) {
        try (InputStream is = ctx.getContentResolver().openInputStream(uri)) {
            if (is == null) return null;
            Bitmap decoded = BitmapFactory.decodeStream(is);
            Bitmap scaled = scaleToTarget(decoded);
            if (decoded != null && decoded != scaled && !decoded.isRecycled()) {
                decoded.recycle();
            }
            return scaled;
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static Bitmap scaleToTarget(Bitmap raw) {
        if (raw == null || raw.isRecycled() || raw.getWidth() <= 0 || raw.getHeight() <= 0) {
            return null;
        }
        int target = 96;
        try {
            if (raw.getWidth() == target && raw.getHeight() == target) {
                return raw.copy(Bitmap.Config.ARGB_8888, false);
            }
            return Bitmap.createScaledBitmap(raw, target, target, true);
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static String safeStr(String s) {
        return s != null ? s : "";
    }
}
