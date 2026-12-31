package com.frost343.spotifyglass.ui;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RadialGradient;
import android.graphics.Shader;
import android.view.View;

import com.frost343.spotifyglass.AppTheme;

/**
 * Ambient multi-orb Aurora backdrop synced with the active GlassPlay theme.
 * Zero animation loop (0% idle CPU).
 */
public final class AuroraBackdropView extends View {
    private final Paint bgPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint orb1Paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint orb2Paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int accent1 = Color.rgb(34, 229, 168);
    private int accent2 = Color.rgb(56, 189, 248);
    private int lastW = -1;
    private int lastH = -1;
    private boolean dirty = true;

    public AuroraBackdropView(Context ctx) {
        super(ctx);
    }

    public void setTheme(AppTheme th) {
        int next1 = th.isLight ? Color.rgb(56, 189, 248) : th.accent1;
        int next2 = th.isLight ? Color.rgb(34, 229, 168) : th.accent2;
        if (next1 != accent1 || next2 != accent2) {
            accent1 = next1;
            accent2 = next2;
            dirty = true;
            invalidate();
        }
    }

    public void releaseShaders() {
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

        float r1 = Math.max(w, h) * 0.52f;
        orb1Paint.setShader(new RadialGradient(
                w * 0.14f, h * 0.08f, r1,
                HubUiKit.withAlpha(accent1, 0.24f),
                HubUiKit.withAlpha(accent1, 0f),
                Shader.TileMode.CLAMP));

        float r2 = Math.max(w, h) * 0.48f;
        orb2Paint.setShader(new RadialGradient(
                w * 0.90f, h * 0.78f, r2,
                HubUiKit.withAlpha(accent2, 0.20f),
                HubUiKit.withAlpha(accent2, 0f),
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
        c.drawRect(0f, 0f, w, h, orb1Paint);
        c.drawRect(0f, 0f, w, h, orb2Paint);
    }
}
