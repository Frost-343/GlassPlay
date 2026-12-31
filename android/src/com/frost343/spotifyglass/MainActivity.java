package com.frost343.spotifyglass;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.AlertDialog;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import com.frost343.spotifyglass.ui.AuroraBackdropView;
import com.frost343.spotifyglass.ui.HubUiKit;
import com.frost343.spotifyglass.ui.HubUiKit.SwitchBadge;
import com.frost343.spotifyglass.ui.PillPreviewView;

import java.util.List;

/**
 * Liquid Glass Control Hub for GlassPlay Mobile / Gaming Edition.
 * Zero external dependencies; compatible with minSdk 26 / javac --release 11.
 */
public class MainActivity extends Activity {
    private static final int TAB_CONTROL = 0;
    private static final int TAB_THEMES = 1;
    private static final int TAB_SYSTEM = 2;

    private AppPrefs prefs;
    private HubUiKit ui;
    private int currentTab = TAB_CONTROL;
    private boolean pendingMediaPermReturn = false;

    // Backdrop & live preview
    private AuroraBackdropView backdropView;
    private PillPreviewView previewView;

    // Header & Hero
    private TextView statusPill;
    private TextView toggleBtn;
    private TextView ghostBtn;
    private LinearLayout quickActionsRow;
    private TextView centerBtn;
    private TextView closeWinBtn;

    // Segmented tabs (Themes & System built lazily on first open to cut idle RAM/views)
    private FrameLayout tabHost;
    private TextView[] tabButtons = new TextView[3];
    private LinearLayout[] tabContainers = new LinearLayout[3];

    // Control tab
    private LinearLayout permsReadyBanner;
    private LinearLayout permsAlertCard;
    private LinearLayout permsAlertRows;
    private LinearLayout[] sizeCards = new LinearLayout[4];
    private TextView[] sizeTitles = new TextView[4];
    private TextView[] sizeSubs = new TextView[4];
    private SwitchBadge pillControlsSwitch;
    private LinearLayout[] tintCards = new LinearLayout[4];
    private TextView[] tintTitles = new TextView[4];
    private TextView opacityValueBadge;
    private SeekBar opacitySeek;
    private SwitchBadge edgeSwitch;
    private SwitchBadge lockSwitch;
    private SwitchBadge autoHideSwitch;
    private SwitchBadge onlyMusicSwitch;
    private TextView cardSizeBadge;
    private LinearLayout[] fpsCards = new LinearLayout[3];
    private TextView[] fpsTitles = new TextView[3];
    private TextView[] fpsSubs = new TextView[3];

    // Themes tab
    private LinearLayout[] themeCards = new LinearLayout[AppTheme.COUNT];
    private TextView[] themeChecks = new TextView[AppTheme.COUNT];

    // System tab
    private TextView overlayBadge;
    private TextView mediaBadge;
    private TextView batteryBadge;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = new AppPrefs(this);
        ui = new HubUiKit(this);
        setupEdgeToEdge();
        buildUi();
        if (getIntent() != null && getIntent().getBooleanExtra("auto_start", false)
                && Settings.canDrawOverlays(this)) {
            if (!OverlayService.isRunning) {
                startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_START));
            }
            closeWindowKeepWidget();
            return;
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        setTaskExcludedFromRecents(false);
        prefs.reload();
        if (opacitySeek != null) {
            opacitySeek.setProgress(Math.max(0, Math.min(85, Math.round(prefs.opacity * 100f) - 10)));
        }
        refreshThemeVisuals();
        refreshStatus();
        if (pendingMediaPermReturn) {
            pendingMediaPermReturn = false;
            if (Build.VERSION.SDK_INT >= 33 && !isNotificationListenerEnabled()) {
                showRestrictedSettingsDialog();
            }
        }
    }

    private void openMediaAccessSettings() {
        pendingMediaPermReturn = true;
        OemCompat.openNotificationListenerSettings(this);
    }

    private void showRestrictedSettingsDialog() {
        new AlertDialog.Builder(this)
                .setTitle("¿Salió bloqueado (Ajuste restringido)?")
                .setMessage("En Android 13+ (especialmente Tecno HiOS, Honor MagicOS y MIUI), "
                        + "las apps instaladas por APK requieren desbloquear «Ajustes restringidos»:\n\n"
                        + "1. Toca «Abrir Info de la app» abajo.\n"
                        + "2. Toca el menú ⋮ (arriba a la derecha) → «Permitir ajustes restringidos».\n"
                        + "3. Regresa aquí y toca «Acceso multimedia» otra vez.")
                .setPositiveButton("Abrir Info de la app", (d, w) -> OemCompat.openAppDetails(this))
                .setNeutralButton("Reintentar", (d, w) -> openMediaAccessSettings())
                .setNegativeButton("Cerrar", null)
                .show();
    }

    @Override
    protected void onStop() {
        super.onStop();
        if (backdropView != null) {
            backdropView.releaseShaders();
        }
        if (OverlayService.isRunning && !pendingMediaPermReturn) {
            setTaskExcludedFromRecents(true);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (OverlayService.isRunning) {
            closeWindowKeepWidget();
            return;
        }
        super.onBackPressed();
    }

    private void closeWindowKeepWidget() {
        if (prefs != null) {
            prefs.widgetWanted = true;
            prefs.save();
        }
        setTaskExcludedFromRecents(true);
        finishAndRemoveTask();
    }

    private void setTaskExcludedFromRecents(boolean exclude) {
        try {
            ActivityManager am = (ActivityManager) getSystemService(Context.ACTIVITY_SERVICE);
            if (am == null) return;
            List<ActivityManager.AppTask> tasks = am.getAppTasks();
            if (tasks != null) {
                for (ActivityManager.AppTask task : tasks) {
                    if (task != null) {
                        task.setExcludeFromRecents(exclude);
                    }
                }
            }
        } catch (Throwable ignored) {}
    }

    @Override
    public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level >= TRIM_MEMORY_UI_HIDDEN && backdropView != null) {
            backdropView.releaseShaders();
        }
    }

    @SuppressWarnings("deprecation")
    private void setupEdgeToEdge() {
        Window win = getWindow();
        if (win == null) return;
        win.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        win.setStatusBarColor(Color.TRANSPARENT);
        win.setNavigationBarColor(Color.TRANSPARENT);
        View decor = win.getDecorView();
        if (decor != null) {
            int flags = View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN;
            decor.setSystemUiVisibility(flags);
        }
    }

    private int dp(float v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private String appVersionName() {
        try {
            String vn = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
            if (vn != null && !vn.isEmpty()) return vn;
        } catch (Throwable ignored) {}
        return "1.8.1";
    }

    private int getStatusBarTopPad() {
        int resId = getResources().getIdentifier("status_bar_height", "dimen", "android");
        if (resId > 0) {
            int px = getResources().getDimensionPixelSize(resId);
            if (px > 0) return px + dp(12f);
        }
        return dp(34f);
    }

    private void buildUi() {
        FrameLayout rootFrame = new FrameLayout(this);

        backdropView = new AuroraBackdropView(this);
        rootFrame.addView(backdropView, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT));

        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setVerticalScrollBarEnabled(false);

        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        content.setPadding(dp(16f), getStatusBarTopPad(), dp(16f), dp(28f));

        // 1. Compact Brand Header + Live Status Pill
        content.addView(buildHeader());

        // 2. Hero Control Card with Live Pill Preview + CTA
        content.addView(buildHeroCard(), cardLp(12f));

        // 3. Segmented Tab Bar (Control | Temas | Sistema)
        content.addView(buildTabBar(), cardLp(12f));

        // 4. Lazy Tab Host (builds only Control at startup; Temas/Sistema on first tap)
        tabHost = new FrameLayout(this);
        tabContainers[TAB_CONTROL] = buildControlTab();
        tabHost.addView(tabContainers[TAB_CONTROL], new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.WRAP_CONTENT));
        content.addView(tabHost, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT));

        // Footer watermark
        TextView wm = new TextView(this);
        wm.setText("Frost_343 · GlassPlay v" + appVersionName());
        wm.setTextSize(10.5f);
        wm.setGravity(Gravity.CENTER);
        wm.setTextColor(Color.argb(105, 220, 232, 245));
        wm.setPadding(0, dp(16f), 0, dp(6f));
        content.addView(wm);

        scroll.addView(content);
        rootFrame.addView(scroll, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT));

        setContentView(rootFrame);
        selectTab(TAB_CONTROL);
        refreshStatus();
    }

    private LinearLayout buildHeader() {
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(2f), 0, dp(2f), dp(14f));

        ImageView icon = new ImageView(this);
        icon.setImageResource(R.drawable.ic_launcher);
        LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(dp(46f), dp(46f));
        iconLp.rightMargin = dp(12f);
        header.addView(icon, iconLp);

        LinearLayout titleCol = new LinearLayout(this);
        titleCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams colLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        colLp.rightMargin = dp(8f);

        TextView title = new TextView(this);
        title.setText("GlassPlay");
        title.setTextSize(20.5f);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setTextColor(Color.WHITE);
        title.setSingleLine(true);
        title.setEllipsize(TextUtils.TruncateAt.END);
        titleCol.addView(title);

        TextView sub = new TextView(this);
        sub.setText("v" + appVersionName() + " · Control Flotante");
        sub.setTextSize(11.5f);
        sub.setTextColor(Color.argb(165, 214, 228, 245));
        sub.setSingleLine(true);
        sub.setEllipsize(TextUtils.TruncateAt.END);
        titleCol.addView(sub);
        header.addView(titleCol, colLp);

        statusPill = new TextView(this);
        statusPill.setTextSize(11f);
        statusPill.setTypeface(Typeface.DEFAULT_BOLD);
        statusPill.setPadding(dp(11f), dp(5f), dp(11f), dp(5f));
        statusPill.setSingleLine(true);
        header.addView(statusPill);

        return header;
    }

    private LinearLayout buildHeroCard() {
        LinearLayout card = makeGlassCard(22f, Color.argb(30, 255, 255, 255), Color.argb(66, 255, 255, 255));
        card.setPadding(dp(14f), dp(14f), dp(14f), dp(14f));

        // Recessed preview stage holding the live miniature Pill
        FrameLayout stage = new FrameLayout(this);
        GradientDrawable stageBg = new GradientDrawable(
                GradientDrawable.Orientation.TL_BR,
                new int[]{Color.argb(115, 6, 10, 18), Color.argb(95, 16, 24, 38)}
        );
        stageBg.setCornerRadius(dp(16f));
        stageBg.setStroke(dp(1f), Color.argb(34, 255, 255, 255));
        stage.setBackground(stageBg);

        previewView = new PillPreviewView(this, prefs);
        stage.addView(previewView, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, dp(64f)));

        LinearLayout.LayoutParams stageLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(64f));
        stageLp.bottomMargin = dp(12f);
        card.addView(stage, stageLp);

        // Primary CTA button (1-tap Start / Stop)
        toggleBtn = new TextView(this);
        toggleBtn.setGravity(Gravity.CENTER);
        toggleBtn.setTextSize(14.5f);
        toggleBtn.setTypeface(Typeface.DEFAULT_BOLD);
        toggleBtn.setSingleLine(true);
        toggleBtn.setEllipsize(TextUtils.TruncateAt.END);
        toggleBtn.setPadding(dp(14f), 0, dp(14f), 0);
        toggleBtn.setOnClickListener(v -> onToggleWidget());
        LinearLayout.LayoutParams ctaLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(48f));
        card.addView(toggleBtn, ctaLp);

        // Quick actions row (Ghost Mode + Centrar + Solo widget)
        quickActionsRow = new LinearLayout(this);
        quickActionsRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams rowLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(40f));
        rowLp.topMargin = dp(9f);

        ghostBtn = new TextView(this);
        ghostBtn.setGravity(Gravity.CENTER);
        ghostBtn.setTextSize(12f);
        ghostBtn.setTypeface(Typeface.DEFAULT_BOLD);
        ghostBtn.setSingleLine(true);
        ghostBtn.setEllipsize(TextUtils.TruncateAt.END);
        ghostBtn.setPadding(dp(8f), 0, dp(8f), 0);
        ghostBtn.setOnClickListener(v -> {
            if (OverlayService.isRunning) {
                startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_TOGGLE_GHOST));
                ghostBtn.postDelayed(this::refreshStatus, 180L);
            }
        });
        LinearLayout.LayoutParams ghostLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 1.05f);
        ghostLp.rightMargin = dp(7f);
        quickActionsRow.addView(ghostBtn, ghostLp);

        centerBtn = new TextView(this);
        centerBtn.setText("Centrar");
        centerBtn.setGravity(Gravity.CENTER);
        centerBtn.setTextSize(12f);
        centerBtn.setTypeface(Typeface.DEFAULT_BOLD);
        centerBtn.setSingleLine(true);
        centerBtn.setEllipsize(TextUtils.TruncateAt.END);
        centerBtn.setPadding(dp(8f), 0, dp(8f), 0);
        centerBtn.setOnClickListener(v -> {
            if (OverlayService.isRunning) {
                startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_CENTER));
            } else {
                prefs.hasPortPos = false;
                prefs.hasLandPos = false;
                prefs.inEdgeMode = false;
                prefs.save();
            }
            Toast.makeText(this, "Pill centrada arriba", Toast.LENGTH_SHORT).show();
        });
        LinearLayout.LayoutParams centerLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 0.85f);
        centerLp.rightMargin = dp(7f);
        quickActionsRow.addView(centerBtn, centerLp);

        closeWinBtn = new TextView(this);
        closeWinBtn.setText("Solo widget");
        closeWinBtn.setGravity(Gravity.CENTER);
        closeWinBtn.setTextSize(12f);
        closeWinBtn.setTypeface(Typeface.DEFAULT_BOLD);
        closeWinBtn.setSingleLine(true);
        closeWinBtn.setEllipsize(TextUtils.TruncateAt.END);
        closeWinBtn.setPadding(dp(8f), 0, dp(8f), 0);
        closeWinBtn.setOnClickListener(v -> {
            if (OverlayService.isRunning) {
                closeWindowKeepWidget();
            }
        });
        LinearLayout.LayoutParams closeLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 1.05f);
        quickActionsRow.addView(closeWinBtn, closeLp);

        card.addView(quickActionsRow, rowLp);

        return card;
    }

    private LinearLayout buildTabBar() {
        LinearLayout bar = new LinearLayout(this);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setPadding(dp(4f), dp(4f), dp(4f), dp(4f));
        GradientDrawable bg = new GradientDrawable();
        bg.setCornerRadius(dp(15f));
        bg.setColor(Color.argb(120, 8, 12, 20));
        bg.setStroke(dp(1f), Color.argb(42, 255, 255, 255));
        bar.setBackground(bg);

        String[] names = new String[]{"Ajustes", "Temas", "Sistema"};
        for (int i = 0; i < 3; i++) {
            final int idx = i;
            TextView tv = new TextView(this);
            tv.setText(names[i]);
            tv.setGravity(Gravity.CENTER);
            tv.setTextSize(12.5f);
            tv.setTypeface(Typeface.DEFAULT_BOLD);
            tv.setSingleLine(true);
            tv.setEllipsize(TextUtils.TruncateAt.END);
            tv.setPadding(dp(6f), 0, dp(6f), 0);
            tv.setOnClickListener(v -> selectTab(idx));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0, dp(36f), 1f);
            bar.addView(tv, lp);
            tabButtons[i] = tv;
        }
        return bar;
    }

    private void selectTab(int tab) {
        currentTab = tab;
        if (tabContainers[tab] == null) {
            LinearLayout built = (tab == TAB_THEMES) ? buildThemesTab() : buildSystemTab();
            tabContainers[tab] = built;
            tabHost.addView(built, new FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT,
                    FrameLayout.LayoutParams.WRAP_CONTENT));
            if (tab == TAB_THEMES) {
                styleThemeCards();
            } else if (tab == TAB_SYSTEM) {
                styleBadge(overlayBadge, Settings.canDrawOverlays(this));
                styleBadge(mediaBadge, isNotificationListenerEnabled());
                styleBadge(batteryBadge, OemCompat.isBatteryOptimizationIgnored(this));
            }
        }
        for (int i = 0; i < 3; i++) {
            if (tabContainers[i] != null) {
                tabContainers[i].setVisibility(i == tab ? View.VISIBLE : View.GONE);
            }
        }
        styleTabButtons();
    }

    private void styleTabButtons() {
        AppTheme th = AppTheme.of(prefs.themeId);
        int ac = th.accent1;
        for (int i = 0; i < 3; i++) {
            TextView tv = tabButtons[i];
            if (tv == null) continue;
            if (i == currentTab) {
                GradientDrawable active = new GradientDrawable();
                active.setCornerRadius(dp(11.5f));
                active.setColor(withAlpha(ac, 0.28f));
                active.setStroke(dp(1f), withAlpha(ac, 0.68f));
                tv.setBackground(active);
                tv.setTextColor(Color.WHITE);
            } else {
                tv.setBackground(null);
                tv.setTextColor(Color.argb(165, 214, 226, 242));
            }
        }
    }

    // -------------------------------------------------------------------------
    // Tab 0: Control
    // -------------------------------------------------------------------------
    private LinearLayout buildControlTab() {
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);

        // Smart permissions banner (compact when all granted)
        permsReadyBanner = new LinearLayout(this);
        permsReadyBanner.setOrientation(LinearLayout.HORIZONTAL);
        permsReadyBanner.setGravity(Gravity.CENTER_VERTICAL);
        permsReadyBanner.setPadding(dp(14f), dp(10f), dp(14f), dp(10f));
        GradientDrawable readyBg = new GradientDrawable();
        readyBg.setCornerRadius(dp(14f));
        readyBg.setColor(Color.argb(38, 30, 215, 130));
        readyBg.setStroke(dp(1f), Color.argb(105, 56, 232, 152));
        permsReadyBanner.setBackground(readyBg);
        permsReadyBanner.setOnClickListener(v -> selectTab(TAB_SYSTEM));

        TextView readyTxt = new TextView(this);
        readyTxt.setText("✓ Permisos listos");
        readyTxt.setTextSize(12f);
        readyTxt.setTypeface(Typeface.DEFAULT_BOLD);
        readyTxt.setTextColor(Color.rgb(122, 248, 178));
        readyTxt.setSingleLine(true);
        permsReadyBanner.addView(readyTxt, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        TextView readyMore = new TextView(this);
        readyMore.setText("Sistema →");
        readyMore.setTextSize(11.5f);
        readyMore.setTextColor(Color.argb(200, 210, 242, 228));
        readyMore.setSingleLine(true);
        permsReadyBanner.addView(readyMore);
        page.addView(permsReadyBanner, cardLp(11f));

        // Attention card shown ONLY when a required permission is missing
        permsAlertCard = makeGlassCard(18f, Color.argb(46, 245, 166, 35), Color.argb(120, 255, 194, 82));
        permsAlertCard.addView(sectionTitle("Faltan permisos para iniciar"));
        permsAlertRows = new LinearLayout(this);
        permsAlertRows.setOrientation(LinearLayout.VERTICAL);
        permsAlertCard.addView(permsAlertRows);
        page.addView(permsAlertCard, cardLp(11f));

        // Pill Size Selector Card (4 sizes: Nano, Mini, Normal, Grande + inline controls toggle)
        LinearLayout sizeCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        sizeCard.addView(sectionTitle("Tamaño y controles de la Pill"));

        LinearLayout sizeRow = new LinearLayout(this);
        sizeRow.setOrientation(LinearLayout.HORIZONTAL);
        String[] titles = new String[]{"Nano", "Mini", "Normal", "Grande"};
        String[] subs = new String[]{"108×24", "126×28", "154×32", "192×32"};
        for (int i = 0; i < 4; i++) {
            final int idx = i;
            LinearLayout tile = new LinearLayout(this);
            tile.setOrientation(LinearLayout.VERTICAL);
            tile.setGravity(Gravity.CENTER);
            tile.setPadding(dp(4f), dp(9f), dp(4f), dp(9f));
            tile.setOnClickListener(v -> {
                prefs.pillSize = idx;
                prefs.save();
                styleSizeCards();
                previewView.invalidate();
                notifyServicePrefs();
            });

            TextView t = new TextView(this);
            t.setText(titles[i]);
            t.setTextSize(12.2f);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setGravity(Gravity.CENTER);
            t.setSingleLine(true);
            tile.addView(t);

            TextView s = new TextView(this);
            s.setText(subs[i]);
            s.setTextSize(9.8f);
            s.setGravity(Gravity.CENTER);
            s.setSingleLine(true);
            s.setPadding(0, dp(2f), 0, 0);
            tile.addView(s);

            LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            if (i < 3) tlp.rightMargin = dp(6f);
            sizeRow.addView(tile, tlp);

            sizeCards[i] = tile;
            sizeTitles[i] = t;
            sizeSubs[i] = s;
        }
        sizeCard.addView(sizeRow);
        LinearLayout.LayoutParams hlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(1f));
        hlp.topMargin = dp(10f);
        View pillDiv = hairline();
        sizeCard.addView(pillDiv, hlp);
        pillControlsSwitch = addSwitchRow(sizeCard, "Botones en la Pill",
                "Play/Pausa y Siguiente directos (clickeables incluso en modo Fantasma)", () -> {
                    prefs.pillControls = !prefs.pillControls;
                    prefs.save();
                    styleSwitches();
                    previewView.invalidate();
                    notifyServicePrefs();
                });
        page.addView(sizeCard, cardLp(11f));

        // FPS Mode Card (3-tile selector: Eco / Equilibrado / Alto)
        LinearLayout fpsCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        fpsCard.addView(sectionTitle("Tasa de fotogramas"));
        LinearLayout fpsRow = new LinearLayout(this);
        fpsRow.setOrientation(LinearLayout.HORIZONTAL);
        String[] fpsLabels = new String[]{"Eco", "Equilibrado", "Alto"};
        String[] fpsHints = new String[]{"Más batería", "Recomendado", "Máx. fluidez"};
        for (int i = 0; i < 3; i++) {
            final int idx = i;
            LinearLayout tile = new LinearLayout(this);
            tile.setOrientation(LinearLayout.VERTICAL);
            tile.setGravity(Gravity.CENTER);
            tile.setPadding(dp(6f), dp(10f), dp(6f), dp(10f));
            tile.setOnClickListener(v -> {
                prefs.fpsMode = idx;
                prefs.save();
                styleFpsCards();
                notifyServicePrefs();
            });

            TextView t = new TextView(this);
            t.setText(fpsLabels[i]);
            t.setTextSize(13f);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setGravity(Gravity.CENTER);
            t.setSingleLine(true);
            tile.addView(t);

            TextView s = new TextView(this);
            s.setText(fpsHints[i]);
            s.setTextSize(10.5f);
            s.setGravity(Gravity.CENTER);
            s.setSingleLine(true);
            s.setPadding(0, dp(2f), 0, 0);
            tile.addView(s);

            LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            if (i < 2) tlp.rightMargin = dp(8f);
            fpsRow.addView(tile, tlp);

            fpsCards[i] = tile;
            fpsTitles[i] = t;
            fpsSubs[i] = s;
        }
        fpsCard.addView(fpsRow);
        page.addView(fpsCard, cardLp(11f));

        // Glass & Behavior Card
        LinearLayout glassCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        glassCard.addView(sectionTitle("Cristal y comportamiento"));

        // Opacity slider row
        LinearLayout opHeader = new LinearLayout(this);
        opHeader.setOrientation(LinearLayout.HORIZONTAL);
        opHeader.setGravity(Gravity.CENTER_VERTICAL);
        TextView opLabel = new TextView(this);
        opLabel.setText("Opacidad del cristal");
        opLabel.setTextSize(13f);
        opLabel.setTypeface(Typeface.DEFAULT_BOLD);
        opLabel.setTextColor(Color.WHITE);
        opLabel.setSingleLine(true);
        opHeader.addView(opLabel, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        opacityValueBadge = new TextView(this);
        opacityValueBadge.setTextSize(11.5f);
        opacityValueBadge.setTypeface(Typeface.DEFAULT_BOLD);
        opacityValueBadge.setPadding(dp(9f), dp(3f), dp(9f), dp(3f));
        opacityValueBadge.setSingleLine(true);
        opHeader.addView(opacityValueBadge);
        glassCard.addView(opHeader);

        opacitySeek = new SeekBar(this);
        opacitySeek.setMax(85); // 10%..95%
        opacitySeek.setProgress(Math.max(0, Math.min(85, Math.round(prefs.opacity * 100f) - 10)));
        opacitySeek.setPadding(dp(8f), dp(8f), dp(8f), dp(10f));
        opacitySeek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                float val = (progress + 10) / 100f;
                opacityValueBadge.setText((progress + 10) + "%");
                if (fromUser) {
                    prefs.opacity = val;
                    previewView.invalidate();
                }
            }

            @Override
            public void onStartTrackingTouch(SeekBar seekBar) {}

            @Override
            public void onStopTrackingTouch(SeekBar seekBar) {
                prefs.opacity = (seekBar.getProgress() + 10) / 100f;
                prefs.save();
                notifyServicePrefs();
            }
        });
        glassCard.addView(opacitySeek, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        glassCard.addView(hairline());
        edgeSwitch = addSwitchRow(glassCard, "Auto-plegar al borde",
                "Se esconde como pestaña lateral en partida", () -> {
                    prefs.edgeSnapEnabled = !prefs.edgeSnapEnabled;
                    if (!prefs.edgeSnapEnabled) prefs.inEdgeMode = false;
                    prefs.save();
                    styleSwitches();
                    notifyServicePrefs();
                });

        glassCard.addView(hairline());
        TextView tintHdr = new TextView(this);
        tintHdr.setText("Tinte de carátula");
        tintHdr.setTextSize(13f);
        tintHdr.setTypeface(Typeface.DEFAULT_BOLD);
        tintHdr.setTextColor(Color.WHITE);
        tintHdr.setPadding(0, dp(10f), 0, dp(2f));
        glassCard.addView(tintHdr);

        TextView tintDesc = new TextView(this);
        tintDesc.setText("Adapta todo el tema al color del álbum");
        tintDesc.setTextSize(11f);
        tintDesc.setTextColor(Color.argb(165, 214, 228, 245));
        tintDesc.setPadding(0, 0, 0, dp(8f));
        glassCard.addView(tintDesc);

        LinearLayout tintRow = new LinearLayout(this);
        tintRow.setOrientation(LinearLayout.HORIZONTAL);
        String[] tintLabels = new String[]{"OFF", "Sutil", "Medio", "Vivo"};
        for (int i = 0; i < 4; i++) {
            final int lvl = i;
            LinearLayout tile = new LinearLayout(this);
            tile.setOrientation(LinearLayout.VERTICAL);
            tile.setGravity(Gravity.CENTER);
            tile.setPadding(dp(4f), dp(8f), dp(4f), dp(8f));
            tile.setOnClickListener(v -> {
                prefs.tintLevel = lvl;
                prefs.save();
                styleTintCards();
                notifyServicePrefs();
            });
            TextView t = new TextView(this);
            t.setText(tintLabels[i]);
            t.setTextSize(12f);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setGravity(Gravity.CENTER);
            t.setSingleLine(true);
            tile.addView(t);

            LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            if (i < 3) tlp.rightMargin = dp(6f);
            tintRow.addView(tile, tlp);
            tintCards[i] = tile;
            tintTitles[i] = t;
        }
        LinearLayout.LayoutParams tintRowLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        tintRowLp.bottomMargin = dp(8f);
        glassCard.addView(tintRow, tintRowLp);

        glassCard.addView(hairline());
        lockSwitch = addSwitchRow(glassCard, "Fijar posición",
                "Evita mover la Pill accidentalmente al jugar", () -> {
                    prefs.lockPosition = !prefs.lockPosition;
                    prefs.save();
                    styleSwitches();
                    notifyServicePrefs();
                });

        glassCard.addView(hairline());
        autoHideSwitch = addSwitchRow(glassCard, "Auto-ocultar sin música",
                "Se oculta cuando no hay reproducción activa", () -> {
                    prefs.autoHideIdle = !prefs.autoHideIdle;
                    prefs.save();
                    styleSwitches();
                    notifyServicePrefs();
                });

        glassCard.addView(hairline());
        onlyMusicSwitch = addSwitchRow(glassCard, "Solo apps de música",
                "Ignora navegadores/video (compatible con Lark Player, Spotify y más)", () -> {
                    prefs.onlyMusicPlayers = !prefs.onlyMusicPlayers;
                    prefs.save();
                    styleSwitches();
                    MediaListenerService.reloadPrefs(this);
                    notifyServicePrefs();
                });

        glassCard.addView(hairline());
        cardSizeBadge = addActionRow(glassCard, "Tamaño de la Card",
                "Arrastra la esquina inferior derecha de la Card o toca para restablecer", v -> {
                    prefs.cardWidthDp = AppPrefs.DEFAULT_CARD_W_DP;
                    prefs.cardHeightDp = AppPrefs.DEFAULT_CARD_H_DP;
                    prefs.save();
                    updateCardSizeBadge();
                    notifyServicePrefs();
                    Toast.makeText(this, "Tamaño de Card restablecido", Toast.LENGTH_SHORT).show();
                });
        updateCardSizeBadge();

        page.addView(glassCard, cardLp(4f));
        return page;
    }

    private void updateCardSizeBadge() {
        if (cardSizeBadge == null) return;
        styleNeutralBadge(cardSizeBadge, Math.round(prefs.cardWidthDp) + "×" + Math.round(prefs.cardHeightDp));
    }

    // -------------------------------------------------------------------------
    // Tab 1: Themes Gallery (19 visual swatches)
    // -------------------------------------------------------------------------
    private LinearLayout buildThemesTab() {
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);

        LinearLayout galleryCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        LinearLayout hdr = new LinearLayout(this);
        hdr.setOrientation(LinearLayout.HORIZONTAL);
        hdr.setGravity(Gravity.CENTER_VERTICAL);
        hdr.setPadding(0, 0, 0, dp(10f));

        TextView title = new TextView(this);
        title.setText("Galería de temas");
        title.setTextSize(13.5f);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setTextColor(Color.WHITE);
        hdr.addView(title, new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        TextView count = new TextView(this);
        count.setText(AppTheme.COUNT + " diseños");
        count.setTextSize(11f);
        count.setTextColor(Color.argb(175, 214, 228, 245));
        hdr.addView(count);
        galleryCard.addView(hdr);

        int totalRows = (AppTheme.COUNT + 2) / 3;
        for (int row = 0; row < totalRows; row++) {
            LinearLayout tRow = new LinearLayout(this);
            tRow.setOrientation(LinearLayout.HORIZONTAL);
            for (int col = 0; col < 3; col++) {
                final int idx = row * 3 + col;
                LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                        0, dp(62f), 1f);
                if (col < 2) tlp.rightMargin = dp(8f);

                if (idx < AppTheme.COUNT) {
                    final AppTheme item = AppTheme.ALL[idx];
                    LinearLayout tile = new LinearLayout(this);
                    tile.setOrientation(LinearLayout.VERTICAL);
                    tile.setPadding(dp(8f), dp(8f), dp(8f), dp(8f));
                    tile.setOnClickListener(v -> {
                        prefs.themeId = item.id;
                        prefs.lightGlass = item.isLight;
                        prefs.save();
                        refreshThemeVisuals();
                        notifyServicePrefs();
                    });

                    // Top row inside swatch: dual-color accent bar + optional check mark
                    LinearLayout topBar = new LinearLayout(this);
                    topBar.setOrientation(LinearLayout.HORIZONTAL);
                    topBar.setGravity(Gravity.CENTER_VERTICAL);

                    View accentStrip = new View(this);
                    GradientDrawable stripBg = new GradientDrawable(
                            GradientDrawable.Orientation.LEFT_RIGHT,
                            new int[]{item.accent1, item.accent2}
                    );
                    stripBg.setCornerRadius(dp(3f));
                    accentStrip.setBackground(stripBg);
                    LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(
                            0, dp(6f), 1f);
                    slp.rightMargin = dp(6f);
                    topBar.addView(accentStrip, slp);

                    TextView check = new TextView(this);
                    check.setText("✓");
                    check.setTextSize(11f);
                    check.setTypeface(Typeface.DEFAULT_BOLD);
                    check.setTextColor(item.isLight ? Color.rgb(18, 28, 42) : item.accent1);
                    topBar.addView(check);
                    tile.addView(topBar);

                    // Spacer pushes label cleanly to lower area
                    View sp = new View(this);
                    tile.addView(sp, new LinearLayout.LayoutParams(1, 0, 1f));

                    TextView lbl = new TextView(this);
                    lbl.setText(item.label);
                    lbl.setTextSize(11.5f);
                    lbl.setTypeface(Typeface.DEFAULT_BOLD);
                    lbl.setTextColor(item.isLight ? Color.rgb(20, 26, 38) : Color.argb(242, 248, 251, 255));
                    lbl.setSingleLine(true);
                    lbl.setEllipsize(TextUtils.TruncateAt.END);
                    tile.addView(lbl);

                    tRow.addView(tile, tlp);
                    themeCards[idx] = tile;
                    themeChecks[idx] = check;
                } else {
                    tRow.addView(new View(this), tlp);
                }
            }
            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            if (row > 0) rlp.topMargin = dp(8f);
            galleryCard.addView(tRow, rlp);
        }

        page.addView(galleryCard, cardLp(4f));
        return page;
    }

    // -------------------------------------------------------------------------
    // Tab 2: System (Permissions, OEM Compatibility, Tips)
    // -------------------------------------------------------------------------
    private LinearLayout buildSystemTab() {
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);

        // Permissions Card
        LinearLayout permCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        permCard.addView(sectionTitle("Permisos necesarios"));

        overlayBadge = addActionRow(permCard, "Superponer sobre juegos",
                "Muestra la Pill encima de otras apps", v -> {
                    if (!Settings.canDrawOverlays(this)) {
                        OemCompat.openOverlayPermission(this);
                    }
                });
        permCard.addView(hairline());

        mediaBadge = addActionRow(permCard, "Acceso multimedia",
                "Compatible con Spotify, Lark Player y reproductores de terceros", v -> openMediaAccessSettings());
        permCard.addView(hairline());

        if (Build.VERSION.SDK_INT >= 33) {
            TextView restrictedBadge = addActionRow(permCard, "Desbloquear ajustes restringidos",
                    "Si sale gris: Info → menú ⋮ → Permitir (Android 13+)", v -> OemCompat.openAppDetails(this));
            styleNeutralBadge(restrictedBadge, "Info app");
            permCard.addView(hairline());
        }

        TextView sysNotifBadge = addActionRow(permCard, "Aviso \"sobre otras apps\"",
                "Opcional: oculta la notificación de Android", v -> OemCompat.openSystemOverlayNotifSettings(this));
        styleNeutralBadge(sysNotifBadge, "Ajustes");
        page.addView(permCard, cardLp(11f));

        // OEM Compatibility Card
        LinearLayout oemCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        oemCard.addView(sectionTitle("Compatibilidad · " + OemCompat.getDeviceSummary()));

        TextView brandPill = new TextView(this);
        brandPill.setText("Perfil: " + OemCompat.getBrandFamilyName(this));
        brandPill.setTextSize(11f);
        brandPill.setTypeface(Typeface.DEFAULT_BOLD);
        brandPill.setTextColor(Color.rgb(122, 245, 182));
        brandPill.setPadding(dp(10f), dp(4f), dp(10f), dp(4f));
        GradientDrawable bpBg = new GradientDrawable();
        bpBg.setCornerRadius(dp(9f));
        bpBg.setColor(Color.argb(38, 34, 229, 168));
        bpBg.setStroke(dp(1f), Color.argb(95, 34, 229, 168));
        brandPill.setBackground(bpBg);
        LinearLayout.LayoutParams bpLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        bpLp.bottomMargin = dp(8f);
        oemCard.addView(brandPill, bpLp);

        batteryBadge = addActionRow(oemCard, "Batería sin restricciones",
                "Evita cierres al jugar en 2.º plano", v -> OemCompat.openBatterySettings(this));
        oemCard.addView(hairline());

        TextView oemPermBadge = addActionRow(oemCard, OemCompat.getOemSettingsTitle(this),
                OemCompat.getOemSettingsSubtitle(this), v -> OemCompat.openOemAutoStartOrPerms(this));
        styleNeutralBadge(oemPermBadge, "Abrir");

        // Clean inset tip callout
        TextView oemTip = new TextView(this);
        oemTip.setText(OemCompat.getBrandTip(this));
        oemTip.setTextSize(11.5f);
        oemTip.setLineSpacing(dp(2.5f), 1f);
        oemTip.setTextColor(Color.argb(198, 222, 234, 248));
        oemTip.setPadding(dp(12f), dp(10f), dp(12f), dp(10f));
        GradientDrawable tipBg = new GradientDrawable();
        tipBg.setCornerRadius(dp(12f));
        tipBg.setColor(Color.argb(58, 8, 12, 20));
        tipBg.setStroke(dp(1f), Color.argb(32, 255, 255, 255));
        oemTip.setBackground(tipBg);
        LinearLayout.LayoutParams tipLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        tipLp.topMargin = dp(10f);
        oemCard.addView(oemTip, tipLp);
        page.addView(oemCard, cardLp(11f));

        // Tips Card
        LinearLayout tipsCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        tipsCard.addView(sectionTitle("Consejos en partida"));
        addTipBullet(tipsCard, "Doble tap en la Pill", "Play / Pausa rápido sin expandir la tarjeta.");
        addTipBullet(tipsCard, "Borde lateral", "Arrastra al borde para plegarla en pestaña (10dp).");
        addTipBullet(tipsCard, "Modo Fantasma", "Deja pasar toques al juego; vuelve aquí para desactivarlo.");
        addTipBullet(tipsCard, "Posición independiente", "Recuerda coordenadas distintas en vertical y horizontal.");
        page.addView(tipsCard, cardLp(4f));

        return page;
    }

    private void addTipBullet(LinearLayout parent, String head, String body) {
        ui.addTipBullet(parent, head, body);
    }

    // -------------------------------------------------------------------------
    // UI Helpers (delegated to HubUiKit)
    // -------------------------------------------------------------------------
    private LinearLayout makeGlassCard(float radiusDp, int fillColor, int strokeColor) {
        return ui.makeGlassCard(radiusDp, fillColor, strokeColor);
    }

    private LinearLayout.LayoutParams cardLp(float bottomMarginDp) {
        return ui.cardLp(bottomMarginDp);
    }

    private TextView sectionTitle(String text) {
        return ui.sectionTitle(text);
    }

    private View hairline() {
        return ui.hairline();
    }

    private TextView addActionRow(LinearLayout parent, String title, String desc, View.OnClickListener click) {
        return ui.addActionRow(parent, title, desc, click);
    }

    private SwitchBadge addSwitchRow(LinearLayout parent, String title, String desc, Runnable onToggle) {
        return ui.addSwitchRow(parent, title, desc, onToggle);
    }

    private void styleSwitch(SwitchBadge sw, boolean on, int accent) {
        ui.styleSwitch(sw, on, accent);
    }

    private void styleNeutralBadge(TextView tv, String label) {
        ui.styleNeutralBadge(tv, label);
    }

    private void styleBadge(TextView tv, boolean ok) {
        ui.styleBadge(tv, ok);
    }

    // -------------------------------------------------------------------------
    // State & Actions
    // -------------------------------------------------------------------------
    private void onToggleWidget() {
        if (OverlayService.isRunning) {
            Intent stop = new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_STOP);
            startService(stop);
            toggleBtn.postDelayed(this::refreshStatus, 200L);
            return;
        }
        if (!Settings.canDrawOverlays(this)) {
            Toast.makeText(this, "Activa primero 'Superponer sobre juegos'", Toast.LENGTH_SHORT).show();
            OemCompat.openOverlayPermission(this);
            return;
        }
        if (!isNotificationListenerEnabled()) {
            Toast.makeText(this, "Activa 'Acceso multimedia' para controlar la música", Toast.LENGTH_SHORT).show();
            openMediaAccessSettings();
            return;
        }

        Intent start = new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_START);
        startService(start);
        toggleBtn.postDelayed(this::refreshStatus, 250L);
    }

    private void notifyServicePrefs() {
        if (OverlayService.isRunning) {
            Intent i = new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_REFRESH_PREFS);
            startService(i);
        }
    }

    private void refreshThemeVisuals() {
        AppTheme th = AppTheme.of(prefs.themeId);
        backdropView.setTheme(th);
        previewView.invalidate();
        styleTabButtons();
        styleSizeCards();
        styleTintCards();
        styleFpsCards();
        styleSwitches();
        styleThemeCards();
        styleOpacityAccent(th);
        updateCardSizeBadge();
    }

    private void styleOpacityAccent(AppTheme th) {
        int pct = Math.round(prefs.opacity * 100f);
        opacityValueBadge.setText(pct + "%");
        opacityValueBadge.setTextColor(Color.WHITE);
        GradientDrawable b = new GradientDrawable();
        b.setCornerRadius(dp(8f));
        b.setColor(withAlpha(th.accent1, 0.30f));
        b.setStroke(dp(1f), withAlpha(th.accent1, 0.65f));
        opacityValueBadge.setBackground(b);

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            opacitySeek.setThumbTintList(ColorStateList.valueOf(Color.WHITE));
            opacitySeek.setProgressTintList(ColorStateList.valueOf(th.accent1));
            opacitySeek.setProgressBackgroundTintList(ColorStateList.valueOf(Color.argb(65, 255, 255, 255)));
        }
    }

    private void styleSizeCards() {
        AppTheme th = AppTheme.of(prefs.themeId);
        for (int i = 0; i < 4; i++) {
            boolean sel = (prefs.pillSize == i);
            GradientDrawable gd = new GradientDrawable();
            gd.setCornerRadius(dp(13f));
            if (sel) {
                gd.setColor(withAlpha(th.accent1, 0.24f));
                gd.setStroke(dp(1.4f), withAlpha(th.accent1, 0.90f));
                sizeTitles[i].setTextColor(Color.WHITE);
                sizeSubs[i].setTextColor(Color.argb(225, 236, 246, 255));
            } else {
                gd.setColor(Color.argb(22, 255, 255, 255));
                gd.setStroke(dp(1f), Color.argb(46, 255, 255, 255));
                sizeTitles[i].setTextColor(Color.argb(215, 232, 240, 250));
                sizeSubs[i].setTextColor(Color.argb(145, 200, 214, 232));
            }
            sizeCards[i].setBackground(gd);
        }
    }

    private void styleTintCards() {
        AppTheme th = AppTheme.of(prefs.themeId);
        for (int i = 0; i < 4; i++) {
            if (tintCards[i] == null) continue;
            boolean sel = (prefs.tintLevel == i);
            GradientDrawable gd = new GradientDrawable();
            gd.setCornerRadius(dp(12f));
            if (sel) {
                gd.setColor(withAlpha(th.accent1, 0.26f));
                gd.setStroke(dp(1.4f), withAlpha(th.accent1, 0.92f));
                tintTitles[i].setTextColor(Color.WHITE);
            } else {
                gd.setColor(Color.argb(22, 255, 255, 255));
                gd.setStroke(dp(1f), Color.argb(46, 255, 255, 255));
                tintTitles[i].setTextColor(Color.argb(210, 232, 240, 250));
            }
            tintCards[i].setBackground(gd);
        }
    }

    private void styleFpsCards() {
        AppTheme th = AppTheme.of(prefs.themeId);
        for (int i = 0; i < 3; i++) {
            boolean sel = (prefs.fpsMode == i);
            GradientDrawable gd = new GradientDrawable();
            gd.setCornerRadius(dp(13f));
            if (sel) {
                gd.setColor(withAlpha(th.accent1, 0.24f));
                gd.setStroke(dp(1.4f), withAlpha(th.accent1, 0.90f));
                fpsTitles[i].setTextColor(Color.WHITE);
                fpsSubs[i].setTextColor(Color.argb(225, 236, 246, 255));
            } else {
                gd.setColor(Color.argb(22, 255, 255, 255));
                gd.setStroke(dp(1f), Color.argb(46, 255, 255, 255));
                fpsTitles[i].setTextColor(Color.argb(215, 232, 240, 250));
                fpsSubs[i].setTextColor(Color.argb(145, 200, 214, 232));
            }
            fpsCards[i].setBackground(gd);
        }
    }

    private void styleSwitches() {
        int ac = AppTheme.of(prefs.themeId).accent1;
        styleSwitch(pillControlsSwitch, prefs.pillControls, ac);
        styleSwitch(edgeSwitch, prefs.edgeSnapEnabled, ac);
        styleSwitch(lockSwitch, prefs.lockPosition, ac);
        styleSwitch(autoHideSwitch, prefs.autoHideIdle, ac);
        styleSwitch(onlyMusicSwitch, prefs.onlyMusicPlayers, ac);
    }

    private void styleThemeCards() {
        for (int i = 0; i < AppTheme.COUNT; i++) {
            if (themeCards[i] == null || themeChecks[i] == null) continue;
            AppTheme item = AppTheme.ALL[i];
            boolean sel = (prefs.themeId == item.id);
            GradientDrawable gd = new GradientDrawable();
            gd.setCornerRadius(dp(13f));
            int bgCol = item.isLight
                    ? Color.rgb(238, 242, 249)
                    : Color.argb(220, Color.red(item.baseRgb), Color.green(item.baseRgb), Color.blue(item.baseRgb));
            gd.setColor(bgCol);
            if (sel) {
                gd.setStroke(dp(2f), item.isLight ? Color.rgb(34, 197, 130) : item.accent1);
                themeChecks[i].setVisibility(View.VISIBLE);
            } else {
                gd.setStroke(dp(1f), item.isLight ? Color.argb(95, 255, 255, 255) : withAlpha(item.accent1, 0.34f));
                themeChecks[i].setVisibility(View.INVISIBLE);
            }
            themeCards[i].setBackground(gd);
        }
    }

    private void refreshStatus() {
        boolean hasOverlay = Settings.canDrawOverlays(this);
        boolean hasMedia = isNotificationListenerEnabled();
        boolean hasBatt = OemCompat.isBatteryOptimizationIgnored(this);

        // System tab badges (only when System tab has been built)
        if (overlayBadge != null) styleBadge(overlayBadge, hasOverlay);
        if (mediaBadge != null) styleBadge(mediaBadge, hasMedia);
        if (batteryBadge != null) styleBadge(batteryBadge, hasBatt);

        // Control tab smart permission banner
        if (hasOverlay && hasMedia) {
            permsReadyBanner.setVisibility(View.VISIBLE);
            permsAlertCard.setVisibility(View.GONE);
        } else {
            permsReadyBanner.setVisibility(View.GONE);
            permsAlertCard.setVisibility(View.VISIBLE);
            permsAlertRows.removeAllViews();
            if (!hasOverlay) {
                TextView b = addActionRow(permsAlertRows, "Superponer sobre juegos",
                        "Necesario para mostrar la Pill flotante", v -> OemCompat.openOverlayPermission(this));
                styleBadge(b, false);
            }
            if (!hasOverlay && !hasMedia) {
                permsAlertRows.addView(hairline());
            }
            if (!hasMedia) {
                TextView b = addActionRow(permsAlertRows, "Acceso multimedia",
                        "Necesario para leer música y controles", v -> openMediaAccessSettings());
                styleBadge(b, false);
                if (Build.VERSION.SDK_INT >= 33) {
                    permsAlertRows.addView(hairline());
                    TextView r = addActionRow(permsAlertRows, "Desbloquear ajustes restringidos",
                            "Android 13+/HiOS: Info → menú ⋮ → Permitir", v -> OemCompat.openAppDetails(this));
                    styleNeutralBadge(r, "Info app");
                }
            }
        }

        // Sync slider value without firing user callback
        opacitySeek.setProgress(Math.max(0, Math.min(85, Math.round(prefs.opacity * 100f) - 10)));

        // Theme-dependent styling
        refreshThemeVisuals();

        // Header live status pill
        GradientDrawable spBg = new GradientDrawable();
        spBg.setCornerRadius(dp(12f));
        if (OverlayService.isRunning && OverlayService.isGhostMode) {
            statusPill.setText("● Fantasma");
            statusPill.setTextColor(Color.rgb(255, 224, 130));
            spBg.setColor(Color.argb(56, 251, 191, 36));
            spBg.setStroke(dp(1f), Color.argb(150, 251, 191, 36));
        } else if (OverlayService.isRunning) {
            statusPill.setText("● Activo");
            statusPill.setTextColor(Color.rgb(112, 248, 185));
            spBg.setColor(Color.argb(46, 34, 229, 168));
            spBg.setStroke(dp(1f), Color.argb(140, 34, 229, 168));
        } else {
            statusPill.setText("○ Inactivo");
            statusPill.setTextColor(Color.argb(195, 210, 224, 240));
            spBg.setColor(Color.argb(28, 255, 255, 255));
            spBg.setStroke(dp(1f), Color.argb(56, 255, 255, 255));
        }
        statusPill.setBackground(spBg);

        // Hero CTA
        GradientDrawable cta;
        if (OverlayService.isRunning) {
            toggleBtn.setText("■  Detener GlassPlay");
            toggleBtn.setTextColor(Color.WHITE);
            cta = new GradientDrawable(
                    GradientDrawable.Orientation.LEFT_RIGHT,
                    new int[]{Color.argb(215, 225, 62, 78), Color.argb(215, 190, 42, 68)}
            );
            cta.setCornerRadius(dp(15f));
            cta.setStroke(dp(1f), Color.argb(145, 255, 145, 158));
        } else {
            toggleBtn.setText("▶  Activar GlassPlay");
            toggleBtn.setTextColor(Color.rgb(6, 18, 24));
            cta = new GradientDrawable(
                    GradientDrawable.Orientation.LEFT_RIGHT,
                    new int[]{Color.rgb(34, 229, 168), Color.rgb(56, 189, 248)}
            );
            cta.setCornerRadius(dp(15f));
            cta.setStroke(dp(1f), Color.argb(150, 220, 255, 250));
        }
        toggleBtn.setBackground(cta);

        // Quick actions row (Ghost Mode + Centrar + Solo widget)
        if (OverlayService.isRunning) {
            quickActionsRow.setVisibility(View.VISIBLE);
            GradientDrawable gbg = new GradientDrawable();
            gbg.setCornerRadius(dp(13f));
            if (OverlayService.isGhostMode) {
                ghostBtn.setText("Salir Fant.");
                ghostBtn.setTextColor(Color.rgb(255, 224, 130));
                gbg.setColor(Color.argb(58, 251, 191, 36));
                gbg.setStroke(dp(1f), Color.argb(165, 251, 191, 36));
            } else {
                ghostBtn.setText("Fantasma");
                ghostBtn.setTextColor(Color.argb(220, 232, 242, 252));
                gbg.setColor(Color.argb(24, 255, 255, 255));
                gbg.setStroke(dp(1f), Color.argb(66, 255, 255, 255));
            }
            ghostBtn.setBackground(gbg);

            int ac = AppTheme.of(prefs.themeId).accent1;
            GradientDrawable cbg = new GradientDrawable();
            cbg.setCornerRadius(dp(13f));
            cbg.setColor(withAlpha(ac, 0.22f));
            cbg.setStroke(dp(1f), withAlpha(ac, 0.72f));
            centerBtn.setTextColor(Color.WHITE);
            centerBtn.setBackground(cbg);

            GradientDrawable wbg = new GradientDrawable();
            wbg.setCornerRadius(dp(13f));
            wbg.setColor(Color.argb(34, 56, 189, 248));
            wbg.setStroke(dp(1f), Color.argb(135, 125, 211, 252));
            closeWinBtn.setTextColor(Color.rgb(224, 244, 255));
            closeWinBtn.setBackground(wbg);
        } else {
            quickActionsRow.setVisibility(View.GONE);
        }
    }

    private boolean isNotificationListenerEnabled() {
        String flat = Settings.Secure.getString(getContentResolver(), "enabled_notification_listeners");
        if (TextUtils.isEmpty(flat)) return false;
        ComponentName me = new ComponentName(this, MediaListenerService.class);
        String target = me.flattenToString();
        String shortTarget = me.flattenToShortString();
        for (String name : flat.split(":")) {
            if (target.equals(name) || shortTarget.equals(name)) {
                return true;
            }
        }
        return false;
    }

    private static int withAlpha(int color, float alpha) {
        return HubUiKit.withAlpha(color, alpha);
    }
}
