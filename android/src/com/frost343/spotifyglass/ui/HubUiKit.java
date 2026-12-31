package com.frost343.spotifyglass.ui;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * Reusable Liquid Glass UI component builders and styling helpers for MainActivity.
 */
public final class HubUiKit {
    public static final class SwitchBadge {
        public final FrameLayout track;
        public final View thumb;

        public SwitchBadge(FrameLayout track, View thumb) {
            this.track = track;
            this.thumb = thumb;
        }
    }

    private final Context ctx;
    private final float density;

    public HubUiKit(Context ctx) {
        this.ctx = ctx;
        this.density = ctx.getResources().getDisplayMetrics().density;
    }

    public int dp(float v) {
        return Math.round(v * density);
    }

    public static int withAlpha(int color, float alpha) {
        int a = Math.max(0, Math.min(255, Math.round(alpha * 255f)));
        return Color.argb(a, Color.red(color), Color.green(color), Color.blue(color));
    }

    public void addTipBullet(LinearLayout parent, String head, String body) {
        LinearLayout row = new LinearLayout(ctx);
        row.setOrientation(LinearLayout.VERTICAL);
        row.setPadding(0, dp(4f), 0, dp(5f));
        TextView h = new TextView(ctx);
        h.setText("•  " + head);
        h.setTextSize(12f);
        h.setTypeface(Typeface.DEFAULT_BOLD);
        h.setTextColor(Color.WHITE);
        row.addView(h);

        TextView b = new TextView(ctx);
        b.setText(body);
        b.setTextSize(11.3f);
        b.setTextColor(Color.argb(170, 214, 228, 245));
        b.setPadding(dp(14f), dp(1f), 0, 0);
        row.addView(b);
        parent.addView(row);
    }

    public LinearLayout makeGlassCard(float radiusDp, int fillColor, int strokeColor) {
        LinearLayout card = new LinearLayout(ctx);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(14f), dp(13f), dp(14f), dp(13f));
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fillColor);
        gd.setCornerRadius(dp(radiusDp));
        gd.setStroke(dp(1f), strokeColor);
        card.setBackground(gd);
        return card;
    }

    public LinearLayout.LayoutParams cardLp(float bottomMarginDp) {
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = dp(bottomMarginDp);
        return lp;
    }

    public TextView sectionTitle(String text) {
        TextView tv = new TextView(ctx);
        tv.setText(text);
        tv.setTextSize(13f);
        tv.setTypeface(Typeface.DEFAULT_BOLD);
        tv.setTextColor(Color.WHITE);
        tv.setSingleLine(true);
        tv.setEllipsize(TextUtils.TruncateAt.END);
        tv.setPadding(0, 0, 0, dp(9f));
        return tv;
    }

    public View hairline() {
        View line = new View(ctx);
        line.setBackgroundColor(Color.argb(26, 255, 255, 255));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, Math.max(1, dp(0.75f)));
        lp.topMargin = dp(4f);
        lp.bottomMargin = dp(4f);
        line.setLayoutParams(lp);
        return line;
    }

    public TextView addActionRow(LinearLayout parent, String title, String desc, View.OnClickListener click) {
        LinearLayout row = new LinearLayout(ctx);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(5f), 0, dp(5f));
        row.setOnClickListener(click);

        LinearLayout textCol = new LinearLayout(ctx);
        textCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        clp.rightMargin = dp(10f);

        TextView t = new TextView(ctx);
        t.setText(title);
        t.setTextSize(12.8f);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setTextColor(Color.WHITE);
        t.setMaxLines(2);
        t.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(t);

        TextView d = new TextView(ctx);
        d.setText(desc);
        d.setTextSize(11f);
        d.setTextColor(Color.argb(165, 214, 228, 245));
        d.setMaxLines(2);
        d.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(d);
        row.addView(textCol, clp);

        TextView badge = new TextView(ctx);
        badge.setTextSize(11f);
        badge.setTypeface(Typeface.DEFAULT_BOLD);
        badge.setPadding(dp(11f), dp(5f), dp(11f), dp(5f));
        badge.setSingleLine(true);
        row.addView(badge);

        parent.addView(row);
        return badge;
    }

    public SwitchBadge addSwitchRow(LinearLayout parent, String title, String desc, Runnable onToggle) {
        LinearLayout row = new LinearLayout(ctx);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(6f), 0, dp(6f));
        row.setOnClickListener(v -> onToggle.run());

        LinearLayout textCol = new LinearLayout(ctx);
        textCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        clp.rightMargin = dp(10f);

        TextView t = new TextView(ctx);
        t.setText(title);
        t.setTextSize(12.8f);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setTextColor(Color.WHITE);
        t.setSingleLine(true);
        t.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(t);

        TextView d = new TextView(ctx);
        d.setText(desc);
        d.setTextSize(10.8f);
        d.setTextColor(Color.argb(162, 214, 228, 245));
        d.setMaxLines(2);
        d.setEllipsize(TextUtils.TruncateAt.END);
        textCol.addView(d);
        row.addView(textCol, clp);

        FrameLayout track = new FrameLayout(ctx);
        FrameLayout.LayoutParams trkLp = new FrameLayout.LayoutParams(dp(44f), dp(24f));
        View thumb = new View(ctx);
        FrameLayout.LayoutParams thmLp = new FrameLayout.LayoutParams(dp(18f), dp(18f));
        thmLp.gravity = Gravity.CENTER_VERTICAL | Gravity.START;
        thmLp.leftMargin = dp(3f);
        track.addView(thumb, thmLp);
        row.addView(track, new LinearLayout.LayoutParams(trkLp.width, trkLp.height));

        parent.addView(row);
        return new SwitchBadge(track, thumb);
    }

    public void styleSwitch(SwitchBadge sw, boolean on, int accent) {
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

        FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) sw.thumb.getLayoutParams();
        lp.leftMargin = on ? dp(23f) : dp(3f);
        sw.thumb.setLayoutParams(lp);
    }

    public void styleNeutralBadge(TextView tv, String label) {
        tv.setText(label);
        GradientDrawable sbg = new GradientDrawable();
        sbg.setCornerRadius(dp(10f));
        sbg.setColor(Color.argb(38, 255, 255, 255));
        sbg.setStroke(dp(1f), Color.argb(82, 255, 255, 255));
        tv.setBackground(sbg);
        tv.setTextColor(Color.argb(232, 238, 246, 255));
    }

    public void styleBadge(TextView tv, boolean ok) {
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
}
