package com.frost343.spotifyglass;

import android.animation.ValueAnimator;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.provider.Settings;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.view.animation.LinearInterpolator;
import android.view.animation.OvershootInterpolator;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

/**
 * Liquid Glass Control Hub for GlassPlay Mobile / Gaming Edition.
 * Zero external dependencies; compatible with minSdk 26 / javac --release 11.
 */
public class MainActivity extends Activity {
    private static final int TAB_CONTROL = 0;
    private static final int TAB_THEMES = 1;
    private static final int TAB_SYSTEM = 2;

    private AppPrefs prefs;
    private int currentTab = TAB_CONTROL;

    // Backdrop & live preview
    private AuroraBackdropView backdropView;
    private PillPreviewView previewView;

    // Header & Hero
    private TextView statusPill;
    private ValueAnimator statusPulseAnimator;
    private TextView toggleBtn;
    private TextView ghostBtn;
    private LinearLayout quickActionsRow;
    private TextView centerBtn;

    // Segmented tabs (Themes & System built lazily on first open to cut idle RAM/views)
    private FrameLayout tabHost;
    private View tabIndicator;
    private LinearLayout tabButtonsRow;
    private TextView[] tabButtons = new TextView[3];
    private LinearLayout[] tabContainers = new LinearLayout[3];

    // Control tab
    private LinearLayout permsReadyBanner;
    private LinearLayout permsAlertCard;
    private LinearLayout permsAlertRows;
    private LinearLayout[] sizeCards = new LinearLayout[3];
    private TextView[] sizeTitles = new TextView[3];
    private TextView[] sizeSubs = new TextView[3];
    private TextView opacityValueBadge;
    private SeekBar opacitySeek;
    private SwitchBadge edgeSwitch;
    private SwitchBadge tintSwitch;
    private SwitchBadge lockSwitch;
    private SwitchBadge autoHideSwitch;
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

    private static final class SwitchBadge {
        final FrameLayout track;
        final View thumb;
        boolean initialized = false;
        boolean lastOn = false;
        SwitchBadge(FrameLayout track, View thumb) {
            this.track = track;
            this.thumb = thumb;
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = new AppPrefs(this);
        setupEdgeToEdge();
        buildUi();
        if (getIntent() != null && getIntent().getBooleanExtra("auto_start", false)
                && Settings.canDrawOverlays(this) && !OverlayService.isRunning) {
            startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_START));
            moveTaskToBack(true);
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        prefs.reload();
        if (backdropView != null) {
            backdropView.startAnim();
        }
        if (previewView != null) {
            previewView.startAnim();
        }
        refreshStatus();
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (backdropView != null) {
            backdropView.stopAnim();
        }
        if (previewView != null) {
            previewView.stopAnim();
        }
        if (statusPulseAnimator != null) {
            statusPulseAnimator.cancel();
            statusPulseAnimator = null;
        }
        if (statusPill != null) {
            statusPill.setAlpha(1f);
        }
    }

    @Override
    protected void onStop() {
        super.onStop();
        if (backdropView != null) {
            backdropView.stopAnim();
            backdropView.releaseShaders();
        }
        if (previewView != null) {
            previewView.stopAnim();
        }
    }

    @Override
    public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level >= TRIM_MEMORY_UI_HIDDEN && backdropView != null) {
            backdropView.stopAnim();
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
        wm.setText("Frost_343 · GlassPlay v1.1.0");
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
        sub.setText("v1.1.0 · Control Flotante");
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

        previewView = new PillPreviewView(this);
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
        attachSpringTouch(toggleBtn);
        LinearLayout.LayoutParams ctaLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(48f));
        card.addView(toggleBtn, ctaLp);

        // Quick actions row (Ghost Mode + Centrar arriba)
        quickActionsRow = new LinearLayout(this);
        quickActionsRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams rowLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(40f));
        rowLp.topMargin = dp(9f);

        ghostBtn = new TextView(this);
        ghostBtn.setGravity(Gravity.CENTER);
        ghostBtn.setTextSize(12.5f);
        ghostBtn.setTypeface(Typeface.DEFAULT_BOLD);
        ghostBtn.setSingleLine(true);
        ghostBtn.setEllipsize(TextUtils.TruncateAt.END);
        ghostBtn.setPadding(dp(12f), 0, dp(12f), 0);
        ghostBtn.setOnClickListener(v -> {
            if (OverlayService.isRunning) {
                startService(new Intent(this, OverlayService.class).setAction(OverlayService.ACTION_TOGGLE_GHOST));
                ghostBtn.postDelayed(this::refreshStatus, 180L);
            }
        });
        attachSpringTouch(ghostBtn);
        LinearLayout.LayoutParams ghostLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 1.25f);
        ghostLp.rightMargin = dp(8f);
        quickActionsRow.addView(ghostBtn, ghostLp);

        centerBtn = new TextView(this);
        centerBtn.setText("Centrar");
        centerBtn.setGravity(Gravity.CENTER);
        centerBtn.setTextSize(12.5f);
        centerBtn.setTypeface(Typeface.DEFAULT_BOLD);
        centerBtn.setSingleLine(true);
        centerBtn.setEllipsize(TextUtils.TruncateAt.END);
        centerBtn.setPadding(dp(12f), 0, dp(12f), 0);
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
        attachSpringTouch(centerBtn);
        LinearLayout.LayoutParams centerLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 0.85f);
        quickActionsRow.addView(centerBtn, centerLp);

        card.addView(quickActionsRow, rowLp);

        return card;
    }

    private FrameLayout buildTabBar() {
        FrameLayout bar = new FrameLayout(this);
        bar.setPadding(dp(4f), dp(4f), dp(4f), dp(4f));
        GradientDrawable bg = new GradientDrawable();
        bg.setCornerRadius(dp(15f));
        bg.setColor(Color.argb(120, 8, 12, 20));
        bg.setStroke(dp(1f), Color.argb(42, 255, 255, 255));
        bar.setBackground(bg);

        // Sliding luminous pill underneath labels
        tabIndicator = new View(this);
        bar.addView(tabIndicator, new FrameLayout.LayoutParams(dp(90f), dp(36f)));

        tabButtonsRow = new LinearLayout(this);
        tabButtonsRow.setOrientation(LinearLayout.HORIZONTAL);
        String[] names = new String[]{"Control", "Temas", "Sistema"};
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
            tabButtonsRow.addView(tv, lp);
            tabButtons[i] = tv;
        }
        bar.addView(tabButtonsRow, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, dp(36f)));
        bar.post(() -> positionTabIndicator(currentTab, false));
        return bar;
    }

    private void positionTabIndicator(int tab, boolean animate) {
        if (tabIndicator == null || tabButtonsRow == null) return;
        int rowW = tabButtonsRow.getWidth();
        if (rowW <= 0) return;
        int segW = rowW / 3;
        FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) tabIndicator.getLayoutParams();
        if (lp.width != segW) {
            lp.width = segW;
            tabIndicator.setLayoutParams(lp);
        }
        float tx = tab * segW;
        if (animate) {
            tabIndicator.animate()
                    .translationX(tx)
                    .setDuration(240L)
                    .setInterpolator(new OvershootInterpolator(1.05f))
                    .start();
        } else {
            tabIndicator.animate().cancel();
            tabIndicator.setTranslationX(tx);
        }
    }

    private void selectTab(int tab) {
        boolean changed = (currentTab != tab);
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
                if (i == tab) {
                    tabContainers[i].setVisibility(View.VISIBLE);
                    if (changed) {
                        tabContainers[i].setAlpha(0f);
                        tabContainers[i].setTranslationY(dp(10f));
                        tabContainers[i].animate()
                                .alpha(1f)
                                .translationY(0f)
                                .setDuration(200L)
                                .start();
                    }
                } else {
                    tabContainers[i].setVisibility(View.GONE);
                }
            }
        }
        styleTabButtons();
        positionTabIndicator(tab, changed);
    }

    private void styleTabButtons() {
        AppTheme th = AppTheme.of(prefs.themeId);
        int ac = th.accent1;
        if (tabIndicator != null) {
            GradientDrawable active = new GradientDrawable();
            active.setCornerRadius(dp(11.5f));
            active.setColor(withAlpha(ac, 0.28f));
            active.setStroke(dp(1f), withAlpha(ac, 0.68f));
            tabIndicator.setBackground(active);
        }
        for (int i = 0; i < 3; i++) {
            TextView tv = tabButtons[i];
            if (tv == null) continue;
            tv.setBackground(null);
            if (i == currentTab) {
                tv.setTextColor(Color.WHITE);
            } else {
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
        attachSpringTouch(permsReadyBanner);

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

        // Pill Size Selector Card
        LinearLayout sizeCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        sizeCard.addView(sectionTitle("Tamaño de la Pill"));

        LinearLayout sizeRow = new LinearLayout(this);
        sizeRow.setOrientation(LinearLayout.HORIZONTAL);
        String[] titles = new String[]{"Nano", "Mini", "Normal"};
        String[] subs = new String[]{"108×24", "126×28", "154×32"};
        for (int i = 0; i < 3; i++) {
            final int idx = i;
            LinearLayout tile = new LinearLayout(this);
            tile.setOrientation(LinearLayout.VERTICAL);
            tile.setGravity(Gravity.CENTER);
            tile.setPadding(dp(6f), dp(10f), dp(6f), dp(10f));
            tile.setOnClickListener(v -> {
                prefs.pillSize = idx;
                prefs.save();
                styleSizeCards();
                previewView.invalidate();
                notifyServicePrefs();
            });
            attachSpringTouch(tile);

            TextView t = new TextView(this);
            t.setText(titles[i]);
            t.setTextSize(13f);
            t.setTypeface(Typeface.DEFAULT_BOLD);
            t.setGravity(Gravity.CENTER);
            t.setSingleLine(true);
            tile.addView(t);

            TextView s = new TextView(this);
            s.setText(subs[i]);
            s.setTextSize(10.5f);
            s.setGravity(Gravity.CENTER);
            s.setSingleLine(true);
            s.setPadding(0, dp(2f), 0, 0);
            tile.addView(s);

            LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            if (i < 2) tlp.rightMargin = dp(8f);
            sizeRow.addView(tile, tlp);

            sizeCards[i] = tile;
            sizeTitles[i] = t;
            sizeSubs[i] = s;
        }
        sizeCard.addView(sizeRow);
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
            attachSpringTouch(tile);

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
        tintSwitch = addSwitchRow(glassCard, "Tinte de carátula",
                "Adapta los acentos al color del álbum", () -> {
                    prefs.adaptiveTint = !prefs.adaptiveTint;
                    prefs.save();
                    styleSwitches();
                    notifyServicePrefs();
                });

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

        page.addView(glassCard, cardLp(4f));
        return page;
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
                    attachSpringTouch(tile);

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
                "Lee canción y controles sin API key", v -> OemCompat.openNotificationListenerSettings(this));
        permCard.addView(hairline());

        TextView sysNotifBadge = addActionRow(permCard, "Aviso \"sobre otras apps\"",
                "Opcional: oculta la notificación de Android", v -> OemCompat.openSystemOverlayNotifSettings(this));
        styleNeutralBadge(sysNotifBadge, "Ajustes");
        page.addView(permCard, cardLp(11f));

        // OEM Compatibility Card
        LinearLayout oemCard = makeGlassCard(18f, Color.argb(26, 255, 255, 255), Color.argb(52, 255, 255, 255));
        oemCard.addView(sectionTitle("Compatibilidad · " + OemCompat.getDeviceSummary()));

        TextView brandPill = new TextView(this);
        brandPill.setText("Perfil: " + OemCompat.getBrandFamilyName());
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

        TextView oemPermBadge = addActionRow(oemCard, OemCompat.getOemSettingsTitle(),
                OemCompat.getOemSettingsSubtitle(), v -> OemCompat.openOemAutoStartOrPerms(this));
        styleNeutralBadge(oemPermBadge, "Abrir");

        // Clean inset tip callout
        TextView oemTip = new TextView(this);
        oemTip.setText(OemCompat.getBrandTip());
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
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.VERTICAL);
        row.setPadding(0, dp(4f), 0, dp(5f));
        TextView h = new TextView(this);
        h.setText("•  " + head);
        h.setTextSize(12f);
        h.setTypeface(Typeface.DEFAULT_BOLD);
        h.setTextColor(Color.WHITE);
        row.addView(h);

        TextView b = new TextView(this);
        b.setText(body);
        b.setTextSize(11.3f);
        b.setTextColor(Color.argb(170, 214, 228, 245));
        b.setPadding(dp(14f), dp(1f), 0, 0);
        row.addView(b);
        parent.addView(row);
    }

    // -------------------------------------------------------------------------
    // UI Helpers
    // -------------------------------------------------------------------------
    @SuppressLint("ClickableViewAccessibility")
    private void attachSpringTouch(View v) {
        v.setOnTouchListener((view, ev) -> {
            int act = ev.getActionMasked();
            if (act == MotionEvent.ACTION_DOWN) {
                view.animate().cancel();
                view.animate().scaleX(0.95f).scaleY(0.95f).setDuration(90L).setInterpolator(null).start();
            } else if (act == MotionEvent.ACTION_UP || act == MotionEvent.ACTION_CANCEL) {
                view.animate().cancel();
                view.animate().scaleX(1f).scaleY(1f).setDuration(190L)
                        .setInterpolator(new OvershootInterpolator(2.0f)).start();
            }
            return false;
        });
    }

    private LinearLayout makeGlassCard(float radiusDp, int fillColor, int strokeColor) {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(14f), dp(13f), dp(14f), dp(13f));
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fillColor);
        gd.setCornerRadius(dp(radiusDp));
        gd.setStroke(dp(1f), strokeColor);
        card.setBackground(gd);
        return card;
    }

    private LinearLayout.LayoutParams cardLp(float bottomMarginDp) {
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = dp(bottomMarginDp);
        return lp;
    }

    private TextView sectionTitle(String text) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(13f);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setTextColor(Color.WHITE);
        tv.setSingleLine(true);
        tv.setEllipsize(TextUtils.TruncateAt.END);
        tv.setPadding(0, 0, 0, dp(9f));
        return tv;
    }

    private View hairline() {
        View line = new View(this);
        line.setBackgroundColor(Color.argb(26, 255, 255, 255));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, Math.max(1, dp(0.75f)));
        lp.topMargin = dp(4f);
        lp.bottomMargin = dp(4f);
        line.setLayoutParams(lp);
        return line;
    }

    private TextView addActionRow(LinearLayout parent, String title, String desc, View.OnClickListener click) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(5f), 0, dp(5f));
        row.setOnClickListener(click);

        LinearLayout textCol = new LinearLayout(this);
        textCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        clp.rightMargin = dp(10f);

        TextView t = new TextView(this);
        t.setText(title);
        t.setTextSize(12.8f);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setTextColor(Color.WHITE);
        t.setMaxLines(2);
        t.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(t);

        TextView d = new TextView(this);
        d.setText(desc);
        d.setTextSize(11f);
        d.setTextColor(Color.argb(165, 214, 228, 245));
        d.setMaxLines(2);
        d.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(d);
        row.addView(textCol, clp);

        TextView badge = new TextView(this);
        badge.setTextSize(11f);
        badge.setTypeface(Typeface.DEFAULT_BOLD);
        badge.setPadding(dp(11f), dp(5f), dp(11f), dp(5f));
        badge.setSingleLine(true);
        row.addView(badge);

        parent.addView(row);
        return badge;
    }

    private SwitchBadge addSwitchRow(LinearLayout parent, String title, String desc, Runnable onToggle) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(6f), 0, dp(6f));
        row.setOnClickListener(v -> onToggle.run());

        LinearLayout textCol = new LinearLayout(this);
        textCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        clp.rightMargin = dp(10f);

        TextView t = new TextView(this);
        t.setText(title);
        t.setTextSize(12.8f);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setTextColor(Color.WHITE);
        t.setSingleLine(true);
        t.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(t);

        TextView d = new TextView(this);
        d.setText(desc);
        d.setTextSize(10.8f);
        d.setTextColor(Color.argb(162, 214, 228, 245));
        d.setMaxLines(2);
        d.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(d);
        row.addView(textCol, clp);

        FrameLayout track = new FrameLayout(this);
        FrameLayout.LayoutParams trkLp = new FrameLayout.LayoutParams(dp(44f), dp(24f));
        View thumb = new View(this);
        FrameLayout.LayoutParams thmLp = new FrameLayout.LayoutParams(dp(18f), dp(18f));
        thmLp.gravity = Gravity.CENTER_VERTICAL | Gravity.START;
        thmLp.leftMargin = dp(3f);
        track.addView(thumb, thmLp);
        row.addView(track, new LinearLayout.LayoutParams(trkLp.width, trkLp.height));

        parent.addView(row);
        return new SwitchBadge(track, thumb);
    }

    private void styleSwitch(SwitchBadge sw, boolean on, int accent) {
        GradientDrawable tBg = new GradientDrawable();
        tBg.setCornerRadius(dp(12f));
        if (on) {
            tBg.setColor(withAlpha(accent, 0.72f));
            tBg.setStroke(dp(1f), withAlpha(accent, 0.95f));
        } else {
            tBg.setColor(Color.argb(42, 255, 255, 255));
            tBg.setStroke(dp(1f), Color.argb(66, 255, 255, 255));
        }
        sw.track.setBackground(tBg);

        GradientDrawable thBg = new GradientDrawable();
        thBg.setShape(GradientDrawable.OVAL);
        thBg.setColor(on ? Color.WHITE : Color.argb(215, 220, 228, 238));
        sw.thumb.setBackground(thBg);

        float targetTx = on ? dp(20f) : 0f;
        if (!sw.initialized) {
            sw.thumb.setTranslationX(targetTx);
            sw.initialized = true;
            sw.lastOn = on;
        } else if (sw.lastOn != on) {
            sw.lastOn = on;
            sw.thumb.animate().cancel();
            sw.thumb.animate()
                    .translationX(targetTx)
                    .setDuration(180L)
                    .setInterpolator(new OvershootInterpolator(1.2f))
                    .start();
        }
    }

    private void styleNeutralBadge(TextView tv, String label) {
        tv.setText(label);
        GradientDrawable sbg = new GradientDrawable();
        sbg.setCornerRadius(dp(10f));
        sbg.setColor(Color.argb(38, 255, 255, 255));
        sbg.setStroke(dp(1f), Color.argb(82, 255, 255, 255));
        tv.setBackground(sbg);
        tv.setTextColor(Color.argb(232, 238, 246, 255));
    }

    private void styleBadge(TextView tv, boolean ok) {
        GradientDrawable gd = new GradientDrawable();
        gd.setCornerRadius(dp(10f));
        if (ok) {
            tv.setText("✓ Listo");
            tv.setTextColor(Color.rgb(112, 248, 168));
            gd.setColor(Color.argb(42, 34, 215, 118));
            gd.setStroke(dp(1f), Color.argb(130, 56, 235, 148));
        } else {
            tv.setText("Activar");
            tv.setTextColor(Color.WHITE);
            gd.setColor(Color.argb(60, 255, 255, 255));
            gd.setStroke(dp(1f), Color.argb(115, 255, 255, 255));
        }
        tv.setBackground(gd);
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
            OemCompat.openNotificationListenerSettings(this);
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
        styleFpsCards();
        styleSwitches();
        styleThemeCards();
        styleOpacityAccent(th);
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
        for (int i = 0; i < 3; i++) {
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
        styleSwitch(edgeSwitch, prefs.edgeSnapEnabled, ac);
        styleSwitch(tintSwitch, prefs.adaptiveTint, ac);
        styleSwitch(lockSwitch, prefs.lockPosition, ac);
        styleSwitch(autoHideSwitch, prefs.autoHideIdle, ac);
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
                        "Necesario para leer música y controles", v -> OemCompat.openNotificationListenerSettings(this));
                styleBadge(b, false);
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
        if (OverlayService.isRunning) {
            if (statusPulseAnimator == null) {
                statusPulseAnimator = ValueAnimator.ofFloat(0.72f, 1f);
                statusPulseAnimator.setDuration(1400L);
                statusPulseAnimator.setRepeatMode(ValueAnimator.REVERSE);
                statusPulseAnimator.setRepeatCount(ValueAnimator.INFINITE);
                statusPulseAnimator.addUpdateListener(a -> statusPill.setAlpha((Float) a.getAnimatedValue()));
                statusPulseAnimator.start();
            }
        } else {
            if (statusPulseAnimator != null) {
                statusPulseAnimator.cancel();
                statusPulseAnimator = null;
            }
            statusPill.setAlpha(1f);
        }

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

        // Quick actions row (Ghost Mode + Centrar)
        if (OverlayService.isRunning) {
            quickActionsRow.setVisibility(View.VISIBLE);
            GradientDrawable gbg = new GradientDrawable();
            gbg.setCornerRadius(dp(13f));
            if (OverlayService.isGhostMode) {
                ghostBtn.setText("Salir Fantasma");
                ghostBtn.setTextColor(Color.rgb(255, 224, 130));
                gbg.setColor(Color.argb(58, 251, 191, 36));
                gbg.setStroke(dp(1f), Color.argb(165, 251, 191, 36));
            } else {
                ghostBtn.setText("Modo Fantasma");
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
        int a = Math.max(0, Math.min(255, Math.round(alpha * 255f)));
        return Color.argb(a, Color.red(color), Color.green(color), Color.blue(color));
    }

    private static float frac01(float v) {
        float r = v - (float) Math.floor(v);
        return r < 0f ? r + 1f : r;
    }

    // -------------------------------------------------------------------------
    // Living Ambient Aurora Backdrop (paused automatically off-screen / 0% idle CPU)
    // -------------------------------------------------------------------------
    private static final class AuroraBackdropView extends View {
        private final float density;
        private final Paint bgPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint orb1Paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint orb2Paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint motePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private int accent1 = Color.rgb(34, 229, 168);
        private int accent2 = Color.rgb(56, 189, 248);
        private int lastW = -1;
        private int lastH = -1;
        private boolean dirty = true;
        private ValueAnimator anim;
        private final long startMs = SystemClock.uptimeMillis();
        private float phase = 0f;

        AuroraBackdropView(Context ctx) {
            super(ctx);
            density = ctx.getResources().getDisplayMetrics().density;
        }

        void startAnim() {
            if (anim != null && anim.isRunning()) return;
            anim = ValueAnimator.ofFloat(0f, 1f);
            anim.setDuration(10000L);
            anim.setRepeatCount(ValueAnimator.INFINITE);
            anim.setInterpolator(new LinearInterpolator());
            anim.addUpdateListener(a -> {
                phase = (SystemClock.uptimeMillis() - startMs) * 0.001f;
                invalidate();
            });
            anim.start();
        }

        void stopAnim() {
            if (anim != null) {
                anim.cancel();
                anim = null;
            }
        }

        @Override
        protected void onDetachedFromWindow() {
            super.onDetachedFromWindow();
            stopAnim();
        }

        void setTheme(AppTheme th) {
            int next1 = th.isLight ? Color.rgb(56, 189, 248) : th.accent1;
            int next2 = th.isLight ? Color.rgb(34, 229, 168) : th.accent2;
            if (next1 != accent1 || next2 != accent2) {
                accent1 = next1;
                accent2 = next2;
                dirty = true;
                invalidate();
            }
        }

        void releaseShaders() {
            bgPaint.setShader(null);
            orb1Paint.setShader(null);
            orb2Paint.setShader(null);
            dirty = true;
        }

        private void rebuildShaders(int w, int h) {
            bgPaint.setShader(new LinearGradient(
                    0f, 0f, w, h,
                    new int[]{Color.rgb(7, 11, 18), Color.rgb(12, 18, 28), Color.rgb(6, 10, 16)},
                    new float[]{0f, 0.52f, 1f},
                    Shader.TileMode.CLAMP));

            // Unit centered RadialGradients translated/scaled each frame (zero per-frame allocs)
            orb1Paint.setShader(new RadialGradient(
                    0f, 0f, 1f,
                    withAlpha(accent1, 0.25f),
                    withAlpha(accent1, 0f),
                    Shader.TileMode.CLAMP));

            orb2Paint.setShader(new RadialGradient(
                    0f, 0f, 1f,
                    withAlpha(accent2, 0.21f),
                    withAlpha(accent2, 0f),
                    Shader.TileMode.CLAMP));

            lastW = w;
            lastH = h;
            dirty = false;
        }

        @Override
        protected void onDraw(Canvas c) {
            int w = getWidth();
            int h = getHeight();
            if (w <= 0 || h <= 0) return;
            if (dirty || w != lastW || h != lastH) {
                rebuildShaders(w, h);
            }
            c.drawRect(0f, 0f, w, h, bgPaint);

            float t = phase;
            float r1 = Math.max(w, h) * 0.56f;
            float x1 = w * (0.18f + 0.14f * (float) Math.sin(t * 0.35));
            float y1 = h * (0.12f + 0.10f * (float) Math.cos(t * 0.27));
            int s1 = c.save();
            c.translate(x1, y1);
            c.scale(r1, r1);
            c.drawCircle(0f, 0f, 1f, orb1Paint);
            c.restoreToCount(s1);

            float r2 = Math.max(w, h) * 0.52f;
            float x2 = w * (0.84f + 0.12f * (float) Math.cos(t * 0.31));
            float y2 = h * (0.76f + 0.10f * (float) Math.sin(t * 0.24));
            int s2 = c.save();
            c.translate(x2, y2);
            c.scale(r2, r2);
            c.drawCircle(0f, 0f, 1f, orb2Paint);
            c.restoreToCount(s2);

            // 8 soft rising ambient glass motes
            for (int i = 0; i < 8; i++) {
                float speed = 0.032f + 0.008f * (i % 3);
                float prog = frac01(t * speed + i * 0.137f);
                float mx = w * (0.08f + ((i * 0.193f + 0.05f) % 0.84f))
                        + (float) Math.sin(t * 0.55 + i * 1.9) * (14f * density);
                float my = h * (1.06f - prog * 1.12f);
                float fade = (float) Math.sin(prog * Math.PI);
                float mr = (1.6f + (i % 3) * 0.8f) * density;
                int base = (i % 2 == 0) ? accent1 : accent2;
                motePaint.setColor(withAlpha(base, 0.22f * fade));
                c.drawCircle(mx, my, mr, motePaint);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Live Animated Miniature Pill Preview (reflects theme, pill size & opacity)
    // -------------------------------------------------------------------------
    private final class PillPreviewView extends View {
        private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint sheenPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final android.text.TextPaint text = new android.text.TextPaint(Paint.ANTI_ALIAS_FLAG);
        private final Path tri = new Path();
        private final Path clipPath = new Path();
        private final Path sparkPath = new Path();
        private final RectF pillRect = new RectF();
        private final RectF arcRect = new RectF();
        private final RectF barRect = new RectF();
        private Shader cachedUnitTint;
        private int unitTintThemeId = -1;
        private ValueAnimator anim;
        private final long startMs = SystemClock.uptimeMillis();
        private float phase = 0f;
        private float curW = -1f;
        private float curH = -1f;

        PillPreviewView(Context ctx) {
            super(ctx);
            stroke.setStyle(Paint.Style.STROKE);
            stroke.setStrokeCap(Paint.Cap.ROUND);
            sheenPaint.setStyle(Paint.Style.STROKE);
        }

        void startAnim() {
            if (anim != null && anim.isRunning()) return;
            anim = ValueAnimator.ofFloat(0f, 1f);
            anim.setDuration(10000L);
            anim.setRepeatCount(ValueAnimator.INFINITE);
            anim.setInterpolator(new LinearInterpolator());
            anim.addUpdateListener(a -> {
                phase = (SystemClock.uptimeMillis() - startMs) * 0.001f;
                invalidate();
            });
            anim.start();
        }

        void stopAnim() {
            if (anim != null) {
                anim.cancel();
                anim = null;
            }
        }

        @Override
        protected void onDetachedFromWindow() {
            super.onDetachedFromWindow();
            stopAnim();
        }

        @Override
        protected void onDraw(Canvas c) {
            int vw = getWidth();
            int vh = getHeight();
            if (vw <= 0 || vh <= 0) return;

            AppTheme th = AppTheme.of(prefs.themeId);
            float scale = 1.44f;
            float targetW = Math.min(vw - dp(24f), dp(prefs.pillWidthDp() * scale));
            float targetH = Math.min(vh - dp(14f), dp(prefs.pillHeightDp() * scale));
            if (curW < 0f || curH < 0f) {
                curW = targetW;
                curH = targetH;
            } else {
                curW += (targetW - curW) * 0.22f;
                curH += (targetH - curH) * 0.22f;
                if (Math.abs(targetW - curW) < 0.5f) curW = targetW;
                if (Math.abs(targetH - curH) < 0.5f) curH = targetH;
            }
            float pw = curW;
            float ph = curH;
            float left = (vw - pw) * 0.5f;
            float top = (vh - ph) * 0.5f;
            pillRect.set(left, top, left + pw, top + ph);

            float rad = Math.min(ph * 0.5f, dp(th.pillRadiusDp * 1.25f));
            clipPath.reset();
            clipPath.addRoundRect(pillRect, rad, rad, Path.Direction.CW);

            // Pill base fill matching AppTheme opacity formula
            float alpha = Math.max(th.baseAlphaMin, Math.min(th.baseAlphaMax,
                    prefs.opacity * th.baseAlphaScale + th.baseAlphaBias));
            fill.setShader(null);
            fill.setColor(withAlpha(th.baseRgb, Math.max(0.28f, alpha)));
            c.drawRoundRect(pillRect, rad, rad, fill);

            // Subtle dual-accent inner tint sheen (unit cached shader scaled per frame, zero allocs)
            if (cachedUnitTint == null || unitTintThemeId != th.id) {
                unitTintThemeId = th.id;
                cachedUnitTint = new LinearGradient(
                        0f, 0f, 1f, 1f,
                        withAlpha(th.accent1, th.isLight ? 0.14f : 0.18f),
                        withAlpha(th.accent2, th.isLight ? 0.10f : 0.14f),
                        Shader.TileMode.CLAMP);
            }

            int clipSave = c.save();
            c.clipPath(clipPath);

            int ts = c.save();
            c.translate(left, top);
            c.scale(pw, ph);
            fill.setShader(cachedUnitTint);
            c.drawRect(0f, 0f, 1f, 1f, fill);
            fill.setShader(null);
            c.restoreToCount(ts);

            // Miniature theme-signature ambient particles
            drawMiniParticles(c, left, top, pw, ph, th, phase);

            // Periodic diagonal glass sheen sweep every ~3.8s
            float sweepCycle = frac01(phase / 3.8f);
            if (sweepCycle < 0.34f) {
                float sp = sweepCycle / 0.34f;
                float sx = left - pw * 0.25f + sp * pw * 1.5f;
                float fade = (float) Math.sin(sp * Math.PI);
                sheenPaint.setStrokeWidth(dp(18f));
                sheenPaint.setColor(Color.argb(Math.round(34f * fade), 255, 255, 255));
                c.drawLine(sx - ph * 0.45f, top - dp(6f), sx + ph * 0.45f, top + ph + dp(6f), sheenPaint);
            }

            c.restoreToCount(clipSave);

            // Crisp Liquid Glass rim border
            stroke.setStrokeWidth(dp(1.25f));
            stroke.setColor(withAlpha(th.rimMidHi, 0.72f));
            c.drawRoundRect(pillRect, rad, rad, stroke);

            // Miniature GlassPlay artwork emblem on left with rotating arc & gentle pulse
            float artD = ph - dp(10f);
            float artCx = left + dp(5f) + artD * 0.5f;
            float artCy = top + ph * 0.5f;
            float ringPulse = 0.72f + 0.28f * (0.5f + 0.5f * (float) Math.sin(phase * 2.8f));
            fill.setColor(th.isLight ? Color.argb(60, 0, 0, 0) : Color.argb(38, 255, 255, 255));
            c.drawCircle(artCx, artCy, artD * 0.5f, fill);
            stroke.setStrokeWidth(dp(1.1f));
            stroke.setColor(withAlpha(th.accent2, 0.35f * ringPulse));
            c.drawCircle(artCx, artCy, artD * 0.36f, stroke);
            float arcR = artD * 0.36f;
            arcRect.set(artCx - arcR, artCy - arcR, artCx + arcR, artCy + arcR);
            stroke.setColor(withAlpha(th.accent2, 0.92f));
            c.drawArc(arcRect, phase * 55f, 118f, false, stroke);

            float tw = artD * 0.15f;
            float tht = artD * 0.18f;
            float ox = artD * 0.03f;
            tri.reset();
            tri.moveTo(artCx - tw * 0.7f + ox, artCy - tht);
            tri.lineTo(artCx + tw * 1.15f + ox, artCy);
            tri.lineTo(artCx - tw * 0.7f + ox, artCy + tht);
            tri.close();
            fill.setColor(withAlpha(th.accent1, 0.98f));
            c.drawPath(tri, fill);

            // Live bouncing Equalizer bars on right (zero allocations)
            float eqRight = left + pw - dp(10f);
            int barCount = 4;
            float barW = dp(2.3f);
            float gap = dp(2.4f);
            float eqW = barCount * barW + (barCount - 1) * gap;
            float eqStart = eqRight - eqW;
            float eqMaxH = ph * 0.44f;
            for (int i = 0; i < barCount; i++) {
                float wave = 0.25f + 0.75f * (0.5f + 0.5f * (float) Math.sin(phase * (3.2f + i * 0.9f) + i * 1.4f));
                float bh = Math.max(dp(3f), eqMaxH * wave);
                float bx = eqStart + i * (barW + gap);
                barRect.set(bx, artCy - bh * 0.5f, bx + barW, artCy + bh * 0.5f);
                fill.setColor(i % 2 == 0 ? th.accent1 : th.accent2);
                c.drawRoundRect(barRect, barW * 0.5f, barW * 0.5f, fill);
            }

            // Title & Theme subtitle
            float tx = artCx + artD * 0.5f + dp(7f);
            float maxTextW = Math.max(dp(20f), eqStart - tx - dp(6f));
            text.setTypeface(Typeface.DEFAULT_BOLD);
            text.setTextSize(dp(prefs.pillSize == AppPrefs.SIZE_NANO ? 10f : 11f));
            text.setColor(th.textMain);
            String titleStr = "GlassPlay";
            if (text.measureText(titleStr) > maxTextW) {
                titleStr = TextUtils.ellipsize(titleStr, text,
                        maxTextW, TextUtils.TruncateAt.END).toString();
            }

            if (prefs.pillSize == AppPrefs.SIZE_NANO) {
                c.drawText(titleStr, tx, artCy + dp(3.6f), text);
            } else {
                c.drawText(titleStr, tx, artCy - dp(1.5f), text);
                text.setTypeface(Typeface.DEFAULT);
                text.setTextSize(dp(9.2f));
                text.setColor(th.textSub);
                String subStr = th.label + " · " + prefs.pillSizeLabel();
                if (text.measureText(subStr) > maxTextW) {
                    subStr = TextUtils.ellipsize(subStr, text,
                            maxTextW, TextUtils.TruncateAt.END).toString();
                }
                c.drawText(subStr, tx, artCy + dp(9.5f), text);
            }
        }

        private void drawMiniParticles(Canvas c, float left, float top, float pw, float ph, AppTheme th, float t) {
            fill.setShader(null);
            stroke.setShader(null);
            switch (th.bg) {
                case AERO_GLASS:
                    for (int i = 0; i < 4; i++) {
                        float prog = frac01(t * (0.14f + 0.03f * (i % 2)) + i * 0.27f);
                        float bx = left + pw * (0.18f + i * 0.21f) + (float) Math.sin(t * 1.4f + i) * dp(2.5f);
                        float by = top + ph * (1.08f - prog * 1.18f);
                        float br = dp(2.0f + (i % 2) * 1.2f);
                        float fade = (float) Math.sin(prog * Math.PI);
                        fill.setColor(withAlpha(Color.rgb(192, 245, 255), 0.14f * fade));
                        c.drawCircle(bx, by, br, fill);
                        stroke.setStrokeWidth(dp(0.65f));
                        stroke.setColor(withAlpha(Color.WHITE, 0.42f * fade));
                        c.drawCircle(bx, by, br, stroke);
                        fill.setColor(withAlpha(Color.WHITE, 0.60f * fade));
                        c.drawCircle(bx - br * 0.34f, by - br * 0.34f, Math.max(dp(0.45f), br * 0.22f), fill);
                    }
                    break;
                case ASTRAL_EXPRESS:
                    for (int i = 0; i < 3; i++) {
                        float pulse = 0.65f + 0.35f * (0.5f + 0.5f * (float) Math.sin(t * 2.6f + i * 2.1f));
                        float sx = left + pw * (0.58f + i * 0.15f);
                        float sy = top + ph * (i == 1 ? 0.68f : 0.28f);
                        float sl = dp(2.4f + (i == 0 ? 1.1f : 0.3f)) * pulse;
                        float tw = sl * 0.24f;
                        sparkPath.reset();
                        sparkPath.moveTo(sx, sy - sl);
                        sparkPath.lineTo(sx + tw, sy - tw);
                        sparkPath.lineTo(sx + sl, sy);
                        sparkPath.lineTo(sx + tw, sy + tw);
                        sparkPath.lineTo(sx, sy + sl);
                        sparkPath.lineTo(sx - tw, sy + tw);
                        sparkPath.lineTo(sx - sl, sy);
                        sparkPath.lineTo(sx - tw, sy - tw);
                        sparkPath.close();
                        fill.setColor(withAlpha(i == 1 ? th.accent2 : th.accent1, 0.72f * pulse));
                        c.drawPath(sparkPath, fill);
                    }
                    break;
                case MYTHIC_CREST:
                    for (int i = 0; i < 4; i++) {
                        float prog = frac01(t * (0.18f + 0.04f * (i % 2)) + i * 0.23f);
                        float ex = left + pw * (0.20f + i * 0.19f) + (float) Math.sin(t * 1.8f + i) * dp(2.2f);
                        float ey = top + ph * (1.06f - prog * 1.16f);
                        float fade = (float) Math.sin(prog * Math.PI);
                        fill.setColor(withAlpha(i % 2 == 0 ? th.accent1 : th.accent2, 0.44f * fade));
                        c.drawCircle(ex, ey, dp(1.2f + (i % 2) * 0.5f), fill);
                    }
                    break;
                case MINECRAFT_GUI:
                    for (int i = 0; i < 4; i++) {
                        float prog = frac01(t * (0.14f + 0.03f * (i % 2)) + i * 0.25f);
                        float px = Math.round(left + pw * (0.18f + i * 0.20f));
                        float py = Math.round(top + ph * (1.06f - prog * 1.14f));
                        float sz = dp(i % 2 == 0 ? 2.8f : 2.1f);
                        float fade = (float) Math.sin(prog * Math.PI);
                        fill.setColor(i % 2 == 0 ? withAlpha(Color.rgb(158, 250, 56), 0.46f * fade)
                                : withAlpha(th.accent1, 0.42f * fade));
                        c.drawRect(px, py, px + sz, py + sz, fill);
                    }
                    break;
                case SILVER_FILIGREE: {
                    float gcx = left + pw - dp(14f);
                    float gcy = top + ph * 0.5f;
                    float gr = ph * 0.42f;
                    stroke.setStrokeWidth(dp(0.95f));
                    stroke.setColor(withAlpha(th.accent2, 0.28f));
                    for (int i = 0; i < 8; i++) {
                        double a = t * 0.65 + i * (Math.PI * 0.25);
                        c.drawLine(
                                gcx + (float) Math.cos(a) * (gr * 0.62f),
                                gcy + (float) Math.sin(a) * (gr * 0.62f),
                                gcx + (float) Math.cos(a) * gr,
                                gcy + (float) Math.sin(a) * gr,
                                stroke);
                    }
                    break;
                }
                case FROST_SLAB:
                    for (int i = 0; i < 4; i++) {
                        float prog = frac01(t * 0.13f + i * 0.24f);
                        float fx = left + pw * (0.18f + i * 0.21f + prog * 0.06f);
                        float fy = top - dp(2f) + prog * (ph + dp(6f));
                        float d = dp(1.5f + (i % 2) * 0.5f);
                        float fade = (float) Math.sin(prog * Math.PI);
                        fill.setColor(withAlpha(Color.rgb(228, 248, 255), 0.36f * fade));
                        sparkPath.reset();
                        sparkPath.moveTo(fx, fy - d);
                        sparkPath.lineTo(fx + d * 0.72f, fy);
                        sparkPath.lineTo(fx, fy + d);
                        sparkPath.lineTo(fx - d * 0.72f, fy);
                        sparkPath.close();
                        c.drawPath(sparkPath, fill);
                    }
                    break;
                default:
                    for (int i = 0; i < 4; i++) {
                        float prog = frac01(t * (0.11f + 0.02f * (i % 2)) + i * 0.26f);
                        float mx = left + pw * (0.18f + i * 0.21f) + (float) Math.sin(t * 0.9f + i) * dp(3f);
                        float my = top + ph * (1.06f - prog * 1.16f);
                        float fade = (float) Math.sin(prog * Math.PI);
                        fill.setColor(withAlpha(i % 2 == 0 ? th.accent1 : th.accent2, 0.22f * fade));
                        c.drawCircle(mx, my, dp(1.8f + (i % 2) * 0.9f), fill);
                    }
                    break;
            }
        }
    }
}
