package com.frost343.spotifyglass.media;

import android.content.Context;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;

import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Package classification, dynamic CATEGORY_APP_MUSIC / MediaBrowserService discovery,
 * friendly label resolution, and app launching for third-party Android music players.
 */
public final class PlayerRegistry {
    public static final String[] KNOWN_LAUNCH_PACKAGES = new String[]{
            "com.dywx.larkplayer",
            "com.spotify.music",
            "com.spotify.lite",
            "com.google.android.apps.youtube.music",
            "app.rvx.android.apps.youtube.music",
            "app.revanced.android.apps.youtube.music",
            "com.sec.android.app.music",
            "com.miui.player",
            "com.maxmpz.audioplayer",
            "in.krosbits.musicolet",
            "com.aimp.player",
            "org.videolan.vlc",
            "com.apple.android.music",
            "deezer.android.app",
            "com.aspiro.tidal",
            "com.amazon.mp3",
            "com.soundcloud.android",
            "com.audiomack",
            "com.piyush.music",
            "com.rhmsoft.pulsar",
            "com.kodarkooperativet.blackplayer",
            "com.musicplayer.blackplayerfree",
            "code.name.monkey.retromusic",
            "com.foobar2000.foobar2000",
            "com.Project100Pi.themusicplayer",
            "com.jetappfactory.jetaudio",
            "com.heytap.music",
            "com.huawei.music",
            "com.hihonor.music",
            "com.android.bbkmusic",
            "com.android.music"
    };

    private static final Map<String, String> playerLabelCache = new HashMap<>();
    private static final Set<String> discoveredMusicPackages = new HashSet<>();
    private static boolean musicPackagesScanned = false;

    private PlayerRegistry() {}

    public static void scanInstalledMusicAppsIfNeeded(Context ctx) {
        if (musicPackagesScanned || ctx == null) return;
        musicPackagesScanned = true;
        try {
            PackageManager pm = ctx.getPackageManager();
            Intent musicIntent = new Intent(Intent.ACTION_MAIN);
            musicIntent.addCategory(Intent.CATEGORY_APP_MUSIC);
            List<ResolveInfo> activities = pm.queryIntentActivities(musicIntent, 0);
            if (activities != null) {
                for (ResolveInfo ri : activities) {
                    if (ri != null && ri.activityInfo != null && ri.activityInfo.packageName != null) {
                        String p = ri.activityInfo.packageName;
                        if (!isBlockedPackage(p) && !isBrowserOrVideoPackage(p)) {
                            discoveredMusicPackages.add(p);
                        }
                    }
                }
            }
            Intent browseIntent = new Intent("android.media.browse.MediaBrowserService");
            List<ResolveInfo> services = pm.queryIntentServices(browseIntent, 0);
            if (services != null) {
                for (ResolveInfo ri : services) {
                    if (ri != null && ri.serviceInfo != null && ri.serviceInfo.packageName != null) {
                        String p = ri.serviceInfo.packageName;
                        if (!isBlockedPackage(p) && !isBrowserOrVideoPackage(p)) {
                            discoveredMusicPackages.add(p);
                        }
                    }
                }
            }
        } catch (Throwable ignored) {}
    }

    public static Set<String> getDiscoveredMusicPackages() {
        return Collections.unmodifiableSet(discoveredMusicPackages);
    }

    public static boolean isBlockedPackage(String pkg) {
        if (pkg == null || pkg.isEmpty()) return true;
        String lower = pkg.toLowerCase(Locale.ROOT);
        return lower.equals("com.frost343.spotifyglass")
                || lower.equals("com.android.systemui")
                || lower.equals("com.android.bluetooth")
                || lower.equals("com.android.phone")
                || lower.contains("telecom")
                || lower.contains("incallui")
                || lower.contains("dialer");
    }

    public static boolean isDedicatedMusicPackage(String pkg) {
        if (pkg == null || pkg.isEmpty()) return false;
        if (discoveredMusicPackages.contains(pkg)) return true;
        String lower = pkg.toLowerCase(Locale.ROOT);
        if (isBrowserOrVideoPackage(lower)) return false;

        return lower.contains("larkplayer")
                || lower.contains("spotify")
                || lower.contains("youtube.music")
                || lower.contains("ytmusic")
                || lower.contains("vanced.music")
                || lower.contains("revanced.music")
                || lower.contains("innertune")
                || lower.contains("rimusic")
                || lower.contains("vimusic")
                || lower.contains("metrolist")
                || lower.contains("outertune")
                || lower.contains("simpmusic")
                || lower.contains("harmonymusic")
                || lower.contains("maxmpz.audioplayer")
                || lower.contains("musicolet")
                || lower.contains("aimp")
                || lower.contains("videolan.vlc")
                || lower.contains("apple.android.music")
                || lower.contains("deezer")
                || lower.contains("tidal")
                || lower.contains("amazon.mp3")
                || lower.contains("amazon.music")
                || lower.contains("soundcloud")
                || lower.contains("pandora")
                || lower.contains("audiomack")
                || lower.contains("anghami")
                || lower.contains("boomplay")
                || lower.contains("jiosaavn")
                || lower.contains("saavn")
                || lower.contains("gaana")
                || lower.contains("wynk")
                || lower.contains("qobuz")
                || lower.contains("bandcamp")
                || lower.contains("resso")
                || lower.contains("napster")
                || lower.contains("shazam")
                || lower.contains("tunein")
                || lower.contains("iheart")
                || lower.contains("plexamp")
                || lower.contains("pocketcasts")
                || lower.contains("antennapod")
                || lower.contains("audible")
                || lower.contains("miui.player")
                || lower.contains("sec.android.app.music")
                || lower.contains("heytap.music")
                || lower.contains("oppo.music")
                || lower.contains("oneplus.music")
                || lower.contains("huawei.music")
                || lower.contains("hihonor.music")
                || lower.contains("bbkmusic")
                || lower.contains("sonyericsson.music")
                || lower.equals("com.android.music")
                || lower.contains("pulsar")
                || lower.contains("blackplayer")
                || lower.contains("retromusic")
                || lower.contains("piyush.music")
                || lower.contains("auxio")
                || lower.contains("foobar2000")
                || lower.contains("neutroncode")
                || lower.contains("usbaudioplayer")
                || lower.contains("symfonik")
                || lower.contains("stellio")
                || lower.contains("jetaudio")
                || lower.contains("themusicplayer")
                || lower.contains("playerpro")
                || lower.contains("gonemad")
                || lower.contains("mediamonkey")
                || lower.contains("salt.music")
                || lower.contains("namida")
                || lower.contains("hiby")
                || lower.contains("fiio")
                || lower.contains("phonograph")
                || lower.contains("gramophone")
                || lower.contains("shuttle")
                || lower.contains("omnia")
                || lower.contains("esound")
                || lower.contains("trebel")
                || lower.contains("musicplayer")
                || lower.contains("audioplayer")
                || lower.contains("mp3player")
                || lower.endsWith(".music");
    }

    public static boolean isBrowserOrVideoPackage(String pkg) {
        if (pkg == null || pkg.isEmpty()) return false;
        String lower = pkg.toLowerCase(Locale.ROOT);
        if (lower.contains("youtube.music") || lower.contains("ytmusic")
                || lower.contains("vanced.music") || lower.contains("revanced.music")) {
            return false;
        }
        return lower.equals("com.google.android.youtube")
                || lower.endsWith(".android.youtube")
                || lower.contains("chrome")
                || lower.contains("firefox")
                || lower.contains("fenix")
                || lower.contains("opera")
                || lower.contains("brave")
                || lower.contains("microsoft.emmx")
                || lower.contains("vivaldi")
                || lower.contains("sbrowser")
                || lower.contains("duckduckgo")
                || lower.contains("kiwibrowser")
                || lower.contains("ucmobile")
                || lower.contains("tiktok")
                || lower.contains("musically")
                || lower.contains("instagram")
                || lower.contains("facebook.katana")
                || lower.contains("facebook.orca")
                || lower.contains("twitter")
                || lower.contains("netflix")
                || lower.contains("primevideo")
                || lower.contains("disneyplus")
                || lower.contains("twitch")
                || lower.contains("bilibili")
                || lower.contains("mxtech.videoplayer")
                || lower.contains("videoplayer");
    }

    public static String resolvePlayerLabel(Context ctx, String pkg) {
        if (pkg == null || pkg.isEmpty()) return "";
        String cached = playerLabelCache.get(pkg);
        if (cached != null) return cached;

        String label = "";
        if (ctx != null) {
            try {
                PackageManager pm = ctx.getPackageManager();
                ApplicationInfo ai = pm.getApplicationInfo(pkg, 0);
                CharSequence cs = pm.getApplicationLabel(ai);
                if (cs != null) {
                    label = cs.toString().trim();
                }
            } catch (Throwable ignored) {}
        }
        if (label.isEmpty()) {
            String lower = pkg.toLowerCase(Locale.ROOT);
            if (lower.contains("larkplayer")) label = "Lark Player";
            else if (lower.contains("spotify")) label = "Spotify";
            else if (lower.contains("youtube.music") || lower.contains("ytmusic")) label = "YT Music";
            else if (lower.contains("maxmpz.audioplayer")) label = "Poweramp";
            else if (lower.contains("musicolet")) label = "Musicolet";
            else if (lower.contains("aimp")) label = "AIMP";
            else if (lower.contains("videolan.vlc")) label = "VLC";
            else if (lower.contains("miui.player")) label = "Mi Music";
            else if (lower.contains("sec.android.app.music")) label = "Samsung Music";
            else if (lower.contains("apple.android.music")) label = "Apple Music";
            else if (lower.contains("deezer")) label = "Deezer";
            else if (lower.contains("soundcloud")) label = "SoundCloud";
            else if (lower.contains("tidal")) label = "TIDAL";
        }
        playerLabelCache.put(pkg, label);
        return label;
    }

    public static boolean tryLaunchPackage(Context ctx, String pkg) {
        if (ctx == null || pkg == null || pkg.isEmpty() || isBlockedPackage(pkg)) return false;
        try {
            Intent launch = ctx.getPackageManager().getLaunchIntentForPackage(pkg);
            if (launch != null) {
                launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                ctx.startActivity(launch);
                return true;
            }
        } catch (Throwable ignored) {}
        return false;
    }
}
