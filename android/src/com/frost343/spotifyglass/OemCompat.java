package com.frost343.spotifyglass;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.hardware.input.InputManager;
import android.net.Uri;
import android.os.Build;
import android.os.PowerManager;
import android.provider.Settings;
import android.widget.Toast;

import java.util.Locale;

/**
 * Multi-brand Android OEM compatibility helper.
 * Supports Xiaomi/Redmi/POCO (MIUI/HyperOS), Samsung (One UI), OPPO/Realme/OnePlus
 * (ColorOS/Realme UI/OxygenOS), Huawei/Honor (EMUI/MagicOS), Vivo/iQOO (FuntouchOS/OriginOS),
 * Motorola, Google Pixel, ASUS/ROG, Nothing, RedMagic/ZTE, Sony and standard AOSP (Android 8–15).
 */
public final class OemCompat {
    public enum Brand {
        XIAOMI,
        SAMSUNG,
        OPPO_REALME,
        ONEPLUS,
        HUAWEI_HONOR,
        VIVO,
        MOTOROLA,
        PIXEL_AOSP
    }

    private OemCompat() {}

    public static Brand detectBrand() {
        String m = safeLower(Build.MANUFACTURER);
        String b = safeLower(Build.BRAND);
        String all = m + " " + b;
        if (all.contains("xiaomi") || all.contains("redmi") || all.contains("poco") || all.contains("blackshark")) {
            return Brand.XIAOMI;
        }
        if (all.contains("samsung")) {
            return Brand.SAMSUNG;
        }
        if (all.contains("oneplus")) {
            return Brand.ONEPLUS;
        }
        if (all.contains("oppo") || all.contains("realme")) {
            return Brand.OPPO_REALME;
        }
        if (all.contains("huawei") || all.contains("honor")) {
            return Brand.HUAWEI_HONOR;
        }
        if (all.contains("vivo") || all.contains("iqoo")) {
            return Brand.VIVO;
        }
        if (all.contains("motorola") || all.contains("moto")) {
            return Brand.MOTOROLA;
        }
        return Brand.PIXEL_AOSP;
    }

    public static String getDeviceSummary() {
        String mfg = Build.MANUFACTURER != null ? Build.MANUFACTURER.trim() : "Android";
        if (!mfg.isEmpty()) {
            mfg = mfg.substring(0, 1).toUpperCase(Locale.ROOT) + mfg.substring(1);
        }
        String model = Build.MODEL != null ? Build.MODEL.trim() : "";
        String label = model.toLowerCase(Locale.ROOT).startsWith(mfg.toLowerCase(Locale.ROOT))
                ? model : (mfg + " " + model).trim();
        return label + " · Android " + Build.VERSION.RELEASE;
    }

    public static String getBrandFamilyName() {
        switch (detectBrand()) {
            case XIAOMI: return "Xiaomi / Redmi / POCO (MIUI / HyperOS)";
            case SAMSUNG: return "Samsung (One UI)";
            case OPPO_REALME: return "OPPO / Realme (ColorOS / Realme UI)";
            case ONEPLUS: return "OnePlus (OxygenOS)";
            case HUAWEI_HONOR: return "Huawei / Honor (EMUI / MagicOS)";
            case VIVO: return "Vivo / iQOO (FuntouchOS / OriginOS)";
            case MOTOROLA: return "Motorola (MyUX / Hello UI)";
            default: return "Android estándar (Pixel / AOSP / Otros)";
        }
    }

    public static String getBrandTip() {
        StringBuilder sb = new StringBuilder();
        switch (detectBrand()) {
            case XIAOMI:
                sb.append("En MIUI/HyperOS activa «Inicio automático», «Ventanas emergentes en 2.º plano» y batería «Sin restricciones» para que Game Turbo no cierre el widget.");
                break;
            case SAMSUNG:
                sb.append("En Samsung One UI pon la batería en «Sin restricciones» y desactiva «Suspender app» en Cuidado del dispositivo para evitar cortes en Game Booster.");
                break;
            case OPPO_REALME:
                sb.append("En ColorOS/Realme UI activa «Inicio automático» y «Permitir actividad en segundo plano» en Uso de batería.");
                break;
            case ONEPLUS:
                sb.append("En OxygenOS activa «Permitir inicio automático» y pon la optimización de batería en «No optimizar».");
                break;
            case HUAWEI_HONOR:
                sb.append("En EMUI/MagicOS entra a «Inicio de aplicaciones», desactiva Gestión automática para GlassPlay y activa los 3 interruptores manuales.");
                break;
            case VIVO:
                sb.append("En FuntouchOS/OriginOS activa «Inicio automático» y «Ventana flotante» desde iManager y selecciona batería sin restricciones.");
                break;
            case MOTOROLA:
                sb.append("En Motorola pon la batería en «Sin restricciones» para que el modo Gametime no cierre el widget en partida.");
                break;
            default:
                sb.append("Pon la batería en «Sin restricciones» para que el sistema mantenga el widget activo sobre juegos a pantalla completa.");
                break;
        }
        if (Build.VERSION.SDK_INT >= 33) {
            sb.append("\n• Android 13+: si «Acceso multimedia» aparece bloqueado, abre Info de la app → menú ⋮ → «Permitir ajustes restringidos».");
        }
        return sb.toString();
    }

    public static boolean isBatteryOptimizationIgnored(Context ctx) {
        try {
            PowerManager pm = (PowerManager) ctx.getSystemService(Context.POWER_SERVICE);
            return pm != null && pm.isIgnoringBatteryOptimizations(ctx.getPackageName());
        } catch (Throwable ignored) {
            return false;
        }
    }

    /**
     * On Android 12+ (API 31+), FLAG_NOT_TOUCHABLE overlays must stay at or below
     * InputManager.getMaximumObscuringOpacityForTouch() (typically 0.8f) so games on
     * Samsung/Pixel/OnePlus/Motorola/HyperOS still receive touches underneath.
     */
    public static float getSafeGhostAlpha(Context ctx) {
        float safe = 0.78f;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            try {
                InputManager im = (InputManager) ctx.getSystemService(Context.INPUT_SERVICE);
                if (im != null) {
                    float maxOp = im.getMaximumObscuringOpacityForTouch();
                    if (maxOp > 0.1f && maxOp <= 1.0f) {
                        safe = Math.min(safe, Math.max(0.15f, maxOp - 0.03f));
                    }
                }
            } catch (Throwable ignored) {}
        }
        return safe;
    }

    public static boolean hasDedicatedOemSettings() {
        Brand b = detectBrand();
        return b == Brand.XIAOMI || b == Brand.OPPO_REALME || b == Brand.ONEPLUS
                || b == Brand.HUAWEI_HONOR || b == Brand.VIVO;
    }

    public static String getOemSettingsTitle() {
        switch (detectBrand()) {
            case XIAOMI: return "Permisos MIUI / HyperOS";
            case OPPO_REALME: return "Inicio automático ColorOS";
            case ONEPLUS: return "Inicio automático OxygenOS";
            case HUAWEI_HONOR: return "Inicio de apps EMUI / MagicOS";
            case VIVO: return "Permisos iManager (Vivo)";
            default: return "Info de la app / Ajustes restringidos";
        }
    }

    public static String getOemSettingsSubtitle() {
        switch (detectBrand()) {
            case XIAOMI: return "Inicio automático y ventanas en 2.º plano";
            case OPPO_REALME: return "Activa inicio automático y 2.º plano";
            case ONEPLUS: return "Evita que OxygenOS cierre el widget";
            case HUAWEI_HONOR: return "Activa gestión manual en segundo plano";
            case VIVO: return "Activa inicio automático y ventana flotante";
            default: return "Menú ⋮ → Permitir ajustes restringidos (Android 13+)";
        }
    }

    public static void openOemAutoStartOrPerms(Context ctx) {
        Brand brand = detectBrand();
        String pkg = ctx.getPackageName();

        if (brand == Brand.XIAOMI) {
            Intent miuiPerms = new Intent("miui.intent.action.APP_PERM_EDITOR");
            miuiPerms.setClassName("com.miui.securitycenter",
                    "com.miui.permcenter.permissions.PermissionsEditorActivity");
            miuiPerms.putExtra("extra_pkgname", pkg);

            Intent miuiAuto = new Intent().setComponent(new ComponentName(
                    "com.miui.securitycenter",
                    "com.miui.permcenter.autostart.AutoStartManagementActivity"));

            if (tryLaunch(ctx, miuiPerms, miuiAuto)) return;
        } else if (brand == Brand.OPPO_REALME) {
            if (tryLaunch(ctx,
                    comp("com.coloros.safecenter", "com.coloros.safecenter.permission.startup.StartupAppListActivity"),
                    comp("com.coloros.safecenter", "com.coloros.safecenter.startupapp.StartupAppListActivity"),
                    comp("com.oppo.safe", "com.oppo.safe.permission.startup.StartupAppListActivity"),
                    comp("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.ONEPLUS) {
            if (tryLaunch(ctx,
                    comp("com.oneplus.security", "com.oneplus.security.chainlaunch.view.ChainLaunchAppListActivity"),
                    comp("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"),
                    comp("com.coloros.safecenter", "com.coloros.safecenter.startupapp.StartupAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.HUAWEI_HONOR) {
            if (tryLaunch(ctx,
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.appcontrol.activity.StartupAppControlActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.optimize.process.ProtectActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.startupmgr.ui.StartupNormalAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.VIVO) {
            if (tryLaunch(ctx,
                    comp("com.vivo.permissionmanager", "com.vivo.permissionmanager.activity.BgStartUpManagerActivity"),
                    comp("com.iqoo.secure", "com.iqoo.secure.ui.phoneoptimize.AddWhiteListActivity"),
                    comp("com.iqoo.secure", "com.iqoo.secure.ui.phoneoptimize.BgStartUpManager"),
                    comp("com.vivo.permissionmanager", "com.vivo.permissionmanager.activity.PurviewTabActivity"))) {
                return;
            }
        }

        openAppDetails(ctx);
    }

    public static void openBatterySettings(Context ctx) {
        Intent ignoreList = new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS);
        Intent samsungBatt = comp("com.samsung.android.lool", "com.samsung.android.sm.battery.ui.BatteryActivity");
        Intent samsungBatt2 = comp("com.samsung.android.sm_cn", "com.samsung.android.sm.battery.ui.BatteryActivity");
        Intent appDetails = appDetailsIntent(ctx);

        if (detectBrand() == Brand.SAMSUNG) {
            if (tryLaunch(ctx, appDetails, samsungBatt, samsungBatt2, ignoreList)) return;
        } else {
            if (tryLaunch(ctx, ignoreList, appDetails)) return;
        }
        Toast.makeText(ctx, "Abre Ajustes → Aplicaciones → GlassPlay → Batería → Sin restricciones", Toast.LENGTH_LONG).show();
    }

    public static void openAppDetails(Context ctx) {
        if (!tryLaunch(ctx, appDetailsIntent(ctx))) {
            Toast.makeText(ctx, "Abre Ajustes → Aplicaciones → GlassPlay", Toast.LENGTH_LONG).show();
        }
    }

    public static void openOverlayPermission(Context ctx) {
        Intent specific = new Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                Uri.parse("package:" + ctx.getPackageName()));
        Intent generic = new Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION);
        if (!tryLaunch(ctx, specific, generic, appDetailsIntent(ctx))) {
            Toast.makeText(ctx, "Activa «Mostrar sobre otras apps» en Ajustes", Toast.LENGTH_LONG).show();
        }
    }

    public static void openNotificationListenerSettings(Context ctx) {
        Intent listener = new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Intent detail = new Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS);
            detail.putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME,
                    new ComponentName(ctx, MediaListenerService.class).flattenToString());
            if (tryLaunch(ctx, detail, listener)) return;
        }
        if (!tryLaunch(ctx, listener, appDetailsIntent(ctx))) {
            Toast.makeText(ctx, "Abre Ajustes → Acceso a notificaciones → GlassPlay", Toast.LENGTH_LONG).show();
        }
    }

    public static void openSystemOverlayNotifSettings(Context ctx) {
        Intent channel = new Intent(Settings.ACTION_CHANNEL_NOTIFICATION_SETTINGS);
        channel.putExtra(Settings.EXTRA_APP_PACKAGE, "android");
        channel.putExtra(Settings.EXTRA_CHANNEL_ID,
                "com.android.server.wm.AlertWindowNotification - " + ctx.getPackageName());

        Intent androidNotifs = new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS);
        androidNotifs.putExtra(Settings.EXTRA_APP_PACKAGE, "android");

        if (!tryLaunch(ctx, channel, androidNotifs, appDetailsIntent(ctx))) {
            Toast.makeText(ctx, "Abre Ajustes → Notificaciones → Sistema Android", Toast.LENGTH_LONG).show();
        }
    }

    private static Intent appDetailsIntent(Context ctx) {
        return new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.parse("package:" + ctx.getPackageName()));
    }

    private static Intent comp(String pkg, String cls) {
        return new Intent().setComponent(new ComponentName(pkg, cls));
    }

    private static boolean tryLaunch(Context ctx, Intent... intents) {
        for (Intent i : intents) {
            if (i == null) continue;
            try {
                if (ctx.getPackageManager().resolveActivity(i, 0) != null) {
                    i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    ctx.startActivity(i);
                    return true;
                }
            } catch (Throwable ignored) {}
        }
        return false;
    }

    private static String safeLower(String s) {
        return s != null ? s.toLowerCase(Locale.ROOT) : "";
    }
}
