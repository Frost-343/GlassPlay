package com.frost343.spotifyglass;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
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
 * (ColorOS/Realme UI/OxygenOS), Honor (MagicOS), Huawei (EMUI/HarmonyOS),
 * Tecno/Infinix/itel (Transsion HiOS/XOS), Vivo/iQOO (FuntouchOS/OriginOS),
 * ZTE/Nubia/RedMagic, ASUS/ROG, Nothing/CMF, Motorola, Lenovo, Meizu and AOSP (Android 8-15).
 */
public final class OemCompat {
    public enum Brand {
        XIAOMI,
        SAMSUNG,
        OPPO_REALME,
        ONEPLUS,
        HONOR,
        HUAWEI,
        TRANSSION,
        VIVO,
        NUBIA_ZTE,
        ASUS,
        NOTHING,
        MOTOROLA,
        LENOVO,
        MEIZU,
        PIXEL_AOSP
    }

    private OemCompat() {}

    /**
     * Detects the OEM brand using Build metadata (manufacturer, brand, model,
     * product, device, display and fingerprint).
     */
    public static Brand detectBrand() {
        String mfg = safeLower(Build.MANUFACTURER);
        String br = safeLower(Build.BRAND);
        String model = safeLower(Build.MODEL);
        String prod = safeLower(Build.PRODUCT);
        String dev = safeLower(Build.DEVICE);
        String disp = safeLower(Build.DISPLAY);
        String fp = safeLower(Build.FINGERPRINT);

        String primary = mfg + " " + br;
        String extended = primary + " " + model + " " + prod + " " + dev + " " + disp + " " + fp;

        // 1. Honor (check before Huawei so Honor devices with legacy Huawei metadata resolve to MagicOS)
        if (primary.contains("honor") || primary.contains("hihonor")
                || extended.contains("magicos") || extended.contains("magicui")) {
            return Brand.HONOR;
        }
        // 2. Transsion group: Tecno / Infinix / itel (HiOS / XOS / itel OS)
        if (primary.contains("tecno") || primary.contains("infinix") || primary.contains("itel")
                || primary.contains("transsion")
                || model.startsWith("tecno") || model.startsWith("infinix") || model.startsWith("itel")
                || disp.contains("hios") || disp.contains("xos") || fp.contains("transsion")) {
            return Brand.TRANSSION;
        }
        // 3. Xiaomi / Redmi / POCO / Black Shark (MIUI / HyperOS)
        if (primary.contains("xiaomi") || primary.contains("redmi") || primary.contains("poco")
                || primary.contains("blackshark") || extended.contains("miui") || extended.contains("hyperos")) {
            return Brand.XIAOMI;
        }
        // 4. Samsung (One UI)
        if (primary.contains("samsung")) {
            return Brand.SAMSUNG;
        }
        // 5. OnePlus (OxygenOS)
        if (primary.contains("oneplus") || extended.contains("oxygenos")) {
            return Brand.ONEPLUS;
        }
        // 6. OPPO / Realme (ColorOS / Realme UI)
        if (primary.contains("oppo") || primary.contains("realme") || extended.contains("coloros")) {
            return Brand.OPPO_REALME;
        }
        // 7. Huawei (EMUI / HarmonyOS)
        if (primary.contains("huawei") || extended.contains("emui")) {
            return Brand.HUAWEI;
        }
        // 8. Vivo / iQOO (FuntouchOS / OriginOS)
        if (primary.contains("vivo") || primary.contains("iqoo")
                || extended.contains("funtouch") || extended.contains("originos")) {
            return Brand.VIVO;
        }
        // 9. Nubia / RedMagic / ZTE
        if (primary.contains("nubia") || primary.contains("redmagic") || primary.contains("zte")
                || model.contains("redmagic") || model.contains("nubia")) {
            return Brand.NUBIA_ZTE;
        }
        // 10. ASUS / ROG Phone
        if (primary.contains("asus") || model.contains("rog") || prod.contains("rog")) {
            return Brand.ASUS;
        }
        // 11. Nothing / CMF
        if (primary.contains("nothing") || primary.contains("cmf")) {
            return Brand.NOTHING;
        }
        // 12. Motorola
        if (primary.contains("motorola") || primary.contains("moto")) {
            return Brand.MOTOROLA;
        }
        // 13. Lenovo / ZUK
        if (primary.contains("lenovo") || primary.contains("zuk")) {
            return Brand.LENOVO;
        }
        // 14. Meizu (Flyme)
        if (primary.contains("meizu") || extended.contains("flyme")) {
            return Brand.MEIZU;
        }
        return Brand.PIXEL_AOSP;
    }

    /**
     * Detects the OEM brand with an extra installed-package fallback when Build metadata
     * is generic (e.g. white-label or regional Transsion/Honor/MIUI builds).
     */
    public static Brand detectBrand(Context ctx) {
        Brand b = detectBrand();
        if (b != Brand.PIXEL_AOSP || ctx == null) {
            return b;
        }
        PackageManager pm = ctx.getPackageManager();
        if (isPkgInstalled(pm, "com.hihonor.systemmanager")) return Brand.HONOR;
        if (isPkgInstalled(pm, "com.transsion.phonemaster") || isPkgInstalled(pm, "com.transsion.powercenter")) {
            return Brand.TRANSSION;
        }
        if (isPkgInstalled(pm, "com.miui.securitycenter")) return Brand.XIAOMI;
        if (isPkgInstalled(pm, "com.huawei.systemmanager")) return Brand.HUAWEI;
        if (isPkgInstalled(pm, "com.oplus.safecenter") || isPkgInstalled(pm, "com.coloros.safecenter")
                || isPkgInstalled(pm, "com.oppo.safe")) return Brand.OPPO_REALME;
        if (isPkgInstalled(pm, "com.oneplus.security")) return Brand.ONEPLUS;
        if (isPkgInstalled(pm, "com.vivo.permissionmanager") || isPkgInstalled(pm, "com.iqoo.secure")) {
            return Brand.VIVO;
        }
        if (isPkgInstalled(pm, "cn.nubia.security2") || isPkgInstalled(pm, "com.zte.heartyservice")) {
            return Brand.NUBIA_ZTE;
        }
        if (isPkgInstalled(pm, "com.asus.mobilemanager")) return Brand.ASUS;
        if (isPkgInstalled(pm, "com.lenovo.security")) return Brand.LENOVO;
        if (isPkgInstalled(pm, "com.meizu.safe")) return Brand.MEIZU;
        return Brand.PIXEL_AOSP;
    }

    public static String getDeviceSummary() {
        String mfg = cleanManufacturer(Build.MANUFACTURER != null ? Build.MANUFACTURER.trim() : "Android");
        String model = Build.MODEL != null ? Build.MODEL.trim() : "";
        String label;
        if (model.isEmpty()) {
            label = mfg;
        } else if (model.toLowerCase(Locale.ROOT).startsWith(mfg.toLowerCase(Locale.ROOT))) {
            label = model;
        } else {
            label = (mfg + " " + model).trim();
        }
        return label + " · Android " + Build.VERSION.RELEASE;
    }

    public static String getBrandFamilyName() {
        return getBrandFamilyName(detectBrand());
    }

    public static String getBrandFamilyName(Context ctx) {
        return getBrandFamilyName(detectBrand(ctx));
    }

    private static String getBrandFamilyName(Brand brand) {
        switch (brand) {
            case XIAOMI: return "Xiaomi / Redmi / POCO (MIUI / HyperOS)";
            case SAMSUNG: return "Samsung (One UI)";
            case OPPO_REALME: return "OPPO / Realme (ColorOS / Realme UI)";
            case ONEPLUS: return "OnePlus (OxygenOS)";
            case HONOR: return "Honor (MagicOS / Magic UI)";
            case HUAWEI: return "Huawei (EMUI / HarmonyOS)";
            case TRANSSION: return "Tecno / Infinix / itel (HiOS / XOS)";
            case VIVO: return "Vivo / iQOO (FuntouchOS / OriginOS)";
            case NUBIA_ZTE: return "Nubia / RedMagic / ZTE";
            case ASUS: return "ASUS / ROG Phone (ROG UI / ZenUI)";
            case NOTHING: return "Nothing / CMF (Nothing OS)";
            case MOTOROLA: return "Motorola (MyUX / Hello UI)";
            case LENOVO: return "Lenovo (ZUI)";
            case MEIZU: return "Meizu (Flyme)";
            default: return "Android estándar (Pixel / AOSP / Otros)";
        }
    }

    public static String getBrandTip() {
        return getBrandTip(detectBrand());
    }

    public static String getBrandTip(Context ctx) {
        return getBrandTip(detectBrand(ctx));
    }

    private static String getBrandTip(Brand brand) {
        StringBuilder sb = new StringBuilder();
        switch (brand) {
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
            case HONOR:
                sb.append("En Honor MagicOS entra a «Inicio de aplicaciones» (Gestor del sistema), desactiva Gestión automática para GlassPlay y activa los 3 interruptores manuales.");
                break;
            case HUAWEI:
                sb.append("En Huawei EMUI entra a «Inicio de aplicaciones», desactiva Gestión automática para GlassPlay y activa los 3 interruptores manuales.");
                break;
            case TRANSSION:
                sb.append("En Tecno/Infinix (HiOS/XOS) abre Phone Master → Gestión de inicio automático, activa GlassPlay y pon la batería en «Sin restricciones» (y bloquéala con el candado en Recientes).");
                break;
            case VIVO:
                sb.append("En FuntouchOS/OriginOS activa «Inicio automático» y «Ventana flotante» desde iManager y selecciona batería sin restricciones.");
                break;
            case NUBIA_ZTE:
                sb.append("En RedMagic/Nubia activa «Inicio automático» y «Permitir ejecución en segundo plano» y pon la batería en «Sin restricciones».");
                break;
            case ASUS:
                sb.append("En ASUS/ROG activa «Inicio automático» en Mobile Manager / PowerMaster y excluye GlassPlay de la optimización de batería.");
                break;
            case NOTHING:
                sb.append("En Nothing OS pon la batería de GlassPlay en «Sin restricciones» para mantener el widget fluido en Modo Juego.");
                break;
            case MOTOROLA:
                sb.append("En Motorola pon la batería en «Sin restricciones» para que el modo Gametime no cierre el widget en partida.");
                break;
            case LENOVO:
                sb.append("En Lenovo ZUI activa «Inicio automático» en Seguridad y pon la batería en «Sin restricciones».");
                break;
            case MEIZU:
                sb.append("En Meizu Flyme permite ejecución en segundo plano en Seguridad y selecciona batería sin restricciones.");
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
     * Samsung/Pixel/OnePlus/Motorola/HyperOS/MagicOS/HiOS still receive touches underneath.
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

    public static boolean hasDedicatedOemSettings(Context ctx) {
        Brand b = detectBrand(ctx);
        return b == Brand.XIAOMI || b == Brand.OPPO_REALME || b == Brand.ONEPLUS
                || b == Brand.HONOR || b == Brand.HUAWEI || b == Brand.TRANSSION
                || b == Brand.VIVO || b == Brand.NUBIA_ZTE || b == Brand.ASUS
                || b == Brand.LENOVO || b == Brand.MEIZU;
    }

    public static String getOemSettingsTitle() {
        return getOemSettingsTitle(detectBrand());
    }

    public static String getOemSettingsTitle(Context ctx) {
        return getOemSettingsTitle(detectBrand(ctx));
    }

    private static String getOemSettingsTitle(Brand brand) {
        switch (brand) {
            case XIAOMI: return "Permisos MIUI / HyperOS";
            case OPPO_REALME: return "Inicio automático ColorOS";
            case ONEPLUS: return "Inicio automático OxygenOS";
            case HONOR: return "Inicio de apps MagicOS";
            case HUAWEI: return "Inicio de apps EMUI";
            case TRANSSION: return "Phone Master (HiOS / XOS)";
            case VIVO: return "Permisos iManager (Vivo)";
            case NUBIA_ZTE: return "Inicio automático Nubia / ZTE";
            case ASUS: return "Mobile Manager (ASUS / ROG)";
            case LENOVO: return "Permisos ZUI (Lenovo)";
            case MEIZU: return "Seguridad Flyme (Meizu)";
            default: return "Info de la app / Ajustes restringidos";
        }
    }

    public static String getOemSettingsSubtitle() {
        return getOemSettingsSubtitle(detectBrand());
    }

    public static String getOemSettingsSubtitle(Context ctx) {
        return getOemSettingsSubtitle(detectBrand(ctx));
    }

    private static String getOemSettingsSubtitle(Brand brand) {
        switch (brand) {
            case XIAOMI: return "Inicio automático y ventanas en 2.º plano";
            case OPPO_REALME: return "Activa inicio automático y 2.º plano";
            case ONEPLUS: return "Evita que OxygenOS cierre el widget";
            case HONOR: return "Activa gestión manual en MagicOS";
            case HUAWEI: return "Activa gestión manual en segundo plano";
            case TRANSSION: return "Activa inicio automático en Tecno / Infinix";
            case VIVO: return "Activa inicio automático y ventana flotante";
            case NUBIA_ZTE: return "Permite inicio automático en 2.º plano";
            case ASUS: return "Activa inicio automático y sin restricciones";
            case LENOVO: return "Permite ejecución en segundo plano";
            case MEIZU: return "Permite ejecución en segundo plano";
            default: return "Menú ⋮ → Permitir ajustes restringidos (Android 13+)";
        }
    }

    public static void openOemAutoStartOrPerms(Context ctx) {
        Brand brand = detectBrand(ctx);
        String pkg = ctx.getPackageName();

        if (brand == Brand.XIAOMI) {
            Intent miuiPerms = new Intent("miui.intent.action.APP_PERM_EDITOR");
            miuiPerms.setClassName("com.miui.securitycenter",
                    "com.miui.permcenter.permissions.PermissionsEditorActivity");
            miuiPerms.putExtra("extra_pkgname", pkg);

            Intent miuiAuto = comp("com.miui.securitycenter",
                    "com.miui.permcenter.autostart.AutoStartManagementActivity");

            if (tryLaunch(ctx, miuiPerms, miuiAuto)) return;
        } else if (brand == Brand.OPPO_REALME) {
            if (tryLaunch(ctx,
                    comp("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"),
                    comp("com.coloros.safecenter", "com.coloros.safecenter.permission.startup.StartupAppListActivity"),
                    comp("com.coloros.safecenter", "com.coloros.safecenter.startupapp.StartupAppListActivity"),
                    comp("com.oppo.safe", "com.oppo.safe.permission.startup.StartupAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.ONEPLUS) {
            if (tryLaunch(ctx,
                    comp("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"),
                    comp("com.oneplus.security", "com.oneplus.security.chainlaunch.view.ChainLaunchAppListActivity"),
                    comp("com.coloros.safecenter", "com.coloros.safecenter.startupapp.StartupAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.HONOR) {
            if (tryLaunch(ctx,
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.startupmgr.ui.StartupNormalAppListActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.appcontrol.activity.StartupAppControlActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.optimize.process.ProtectActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.power.ui.HwPowerManagerActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.mainscreen.MainScreenActivity"),
                    // Legacy Honor models running EMUI-based Magic UI
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.appcontrol.activity.StartupAppControlActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.optimize.process.ProtectActivity"))) {
                return;
            }
        } else if (brand == Brand.HUAWEI) {
            if (tryLaunch(ctx,
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.appcontrol.activity.StartupAppControlActivity"),
                    comp("com.huawei.systemmanager", "com.huawei.systemmanager.optimize.process.ProtectActivity"),
                    comp("com.hihonor.systemmanager", "com.hihonor.systemmanager.startupmgr.ui.StartupNormalAppListActivity"))) {
                return;
            }
        } else if (brand == Brand.TRANSSION) {
            if (tryLaunch(ctx,
                    comp("com.transsion.phonemaster", "com.cyin.himgr.autostart.AutoStartActivity"),
                    comp("com.transsion.phonemaster", "com.cyin.himgr.autostart.AutoStartManagementActivity"),
                    comp("com.transsion.phonemaster", "com.transsion.phonemaster.autostart.AutoStartActivity"),
                    comp("com.transsion.powercenter", "com.transsion.powercenter.PowerCenterActivity"),
                    comp("com.transsion.powercenter", "com.transsion.powercenter.ui.PowerSavingMainActivity"),
                    ctx.getPackageManager().getLaunchIntentForPackage("com.transsion.phonemaster"))) {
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
        } else if (brand == Brand.NUBIA_ZTE) {
            if (tryLaunch(ctx,
                    comp("cn.nubia.security2", "cn.nubia.security.appmanage.selfstart.ui.SelfStartActivity"),
                    comp("com.zte.heartyservice", "com.zte.heartyservice.autorun.AppAutoRunManager"))) {
                return;
            }
        } else if (brand == Brand.ASUS) {
            if (tryLaunch(ctx,
                    comp("com.asus.mobilemanager", "com.asus.mobilemanager.autostart.AutoStartActivity"),
                    comp("com.asus.mobilemanager", "com.asus.mobilemanager.powersaver.PowerSaverSettings"),
                    comp("com.asus.mobilemanager", "com.asus.mobilemanager.MainActivity"))) {
                return;
            }
        } else if (brand == Brand.LENOVO) {
            if (tryLaunch(ctx,
                    comp("com.lenovo.security", "com.lenovo.security.purebackground.PureBackgroundActivity"))) {
                return;
            }
        } else if (brand == Brand.MEIZU) {
            Intent flyme = new Intent("com.meizu.safe.security.SHOW_APPSEC");
            flyme.setPackage("com.meizu.safe");
            flyme.putExtra("packageName", pkg);
            if (tryLaunch(ctx, flyme)) {
                return;
            }
        }

        openAppDetails(ctx);
    }

    public static void openBatterySettings(Context ctx) {
        Intent ignoreList = new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS);
        Intent samsungBatt = comp("com.samsung.android.lool", "com.samsung.android.sm.battery.ui.BatteryActivity");
        Intent samsungBatt2 = comp("com.samsung.android.sm_cn", "com.samsung.android.sm.battery.ui.BatteryActivity");
        Intent transsionBatt = comp("com.transsion.powercenter", "com.transsion.powercenter.PowerCenterActivity");
        Intent appDetails = appDetailsIntent(ctx);

        Brand brand = detectBrand(ctx);
        if (brand == Brand.SAMSUNG) {
            if (tryLaunch(ctx, appDetails, samsungBatt, samsungBatt2, ignoreList)) return;
        } else if (brand == Brand.TRANSSION) {
            if (tryLaunch(ctx, ignoreList, transsionBatt, appDetails)) return;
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
        // On Tecno/Infinix HiOS Android 13+, opening the full list first ensures tapping GlassPlay
        // triggers the system "Restricted setting" dialog, which unlocks the ⋮ menu in App Info.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
                && !(Build.VERSION.SDK_INT >= 33 && detectBrand(ctx) == Brand.TRANSSION)) {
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

    private static boolean isPkgInstalled(PackageManager pm, String pkg) {
        try {
            pm.getPackageInfo(pkg, 0);
            return true;
        } catch (Throwable ignored) {
            return false;
        }
    }

    private static boolean tryLaunch(Context ctx, Intent... intents) {
        PackageManager pm = ctx.getPackageManager();
        for (Intent i : intents) {
            if (i == null) continue;
            try {
                ResolveInfo ri = pm.resolveActivity(i, PackageManager.MATCH_DEFAULT_ONLY);
                if (ri == null) {
                    ri = pm.resolveActivity(i, 0);
                }
                if (ri != null && ri.activityInfo != null && ri.activityInfo.exported) {
                    i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    ctx.startActivity(i);
                    return true;
                }
            } catch (Throwable ignored) {}
        }
        return false;
    }

    private static String cleanManufacturer(String raw) {
        if (raw.isEmpty()) return "Android";
        String low = raw.toLowerCase(Locale.ROOT);
        if (low.startsWith("tecno")) return "TECNO";
        if (low.startsWith("infinix")) return "Infinix";
        if (low.startsWith("itel")) return "itel";
        if (low.startsWith("honor") || low.startsWith("hihonor")) return "HONOR";
        if (low.startsWith("huawei")) return "HUAWEI";
        return raw.substring(0, 1).toUpperCase(Locale.ROOT) + raw.substring(1);
    }

    private static String safeLower(String s) {
        return s != null ? s.toLowerCase(Locale.ROOT) : "";
    }
}
