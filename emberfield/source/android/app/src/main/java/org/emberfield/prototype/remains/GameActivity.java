package org.emberfield.prototype.remains;

import android.app.NativeActivity;
import android.os.Build;
import android.os.Bundle;
import android.graphics.Insets;
import android.view.DisplayCutout;
import android.view.Display;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.hardware.display.DisplayManager;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

/** Android-only window shell. Gameplay, renderer and UI remain Rust. */
public class GameActivity extends NativeActivity {
    static { System.loadLibrary("emberfield"); }
    private static native void nativeSetInsets(int left, int top, int right, int bottom);
    private static native void nativeSetRefresh(int requestedMilliHz, int actualMilliHz);
    private Surface gameSurface;
    private boolean resumed;
    private boolean focused;
    private DisplayManager displays;
    private final DisplayManager.DisplayListener displayListener = new DisplayManager.DisplayListener() {
        @Override public void onDisplayAdded(int id) { }
        @Override public void onDisplayRemoved(int id) { }
        @Override public void onDisplayChanged(int id) { reportRefresh(); }
    };
    private float requestedHz;
    private void reportRefresh() {
        Display d = getWindowManager().getDefaultDisplay();
        nativeSetRefresh(Math.round(requestedHz*1000), d == null ? 0 : Math.round(d.getRefreshRate()*1000));
    }
    /** A request, NOT proof of frame production; OS may override for thermals/battery. */
    private void refreshPolicy() {
        Display d = getWindowManager().getDefaultDisplay();
        boolean active = resumed && focused && gameSurface != null && gameSurface.isValid();
        WindowManager.LayoutParams p = getWindow().getAttributes();
        float target = 0;
        int modeId = 0;
        if (active && d != null) {
            Display.Mode current = d.getMode();
            Display.Mode[] modes=d.getSupportedModes();
            int[] widths=new int[modes.length], heights=new int[modes.length];
            float[] rates=new float[modes.length];int currentIndex=0;
            for (int i=0;i<modes.length;i++) {
                widths[i]=modes[i].getPhysicalWidth();heights[i]=modes[i].getPhysicalHeight();rates[i]=modes[i].getRefreshRate();
                if (modes[i].getModeId()==current.getModeId()) currentIndex=i;
            }
            Display.Mode best=modes[RefreshPolicy.choose(widths,heights,rates,currentIndex)];
            target=best.getRefreshRate();modeId=best.getModeId();
        }
        if (p.preferredDisplayModeId != modeId || p.preferredRefreshRate != target) {
            p.preferredDisplayModeId=modeId;p.preferredRefreshRate=target;
            getWindow().setAttributes(p);
        }
        if (Build.VERSION.SDK_INT>=30 && gameSurface!=null && gameSurface.isValid()) {
            try {
                if (Build.VERSION.SDK_INT>=31) gameSurface.setFrameRate(target,
                    Surface.FRAME_RATE_COMPATIBILITY_DEFAULT, Surface.CHANGE_FRAME_RATE_ONLY_IF_SEAMLESS);
                else gameSurface.setFrameRate(target, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
            } catch (IllegalArgumentException | IllegalStateException e) {
                android.util.Log.w("EmberfieldRefresh", "Surface changed during refresh request", e);
            }
        }
        requestedHz=target;reportRefresh();
    }
    @Override public void surfaceCreated(SurfaceHolder holder) {
        super.surfaceCreated(holder);gameSurface=holder.getSurface();refreshPolicy();
    }
    @Override public void surfaceChanged(SurfaceHolder holder,int format,int width,int height) {
        super.surfaceChanged(holder,format,width,height);gameSurface=holder.getSurface();refreshPolicy();
    }
    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        gameSurface=null;refreshPolicy();super.surfaceDestroyed(holder);
    }
    private void immersive() {
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
        View decor = getWindow().getDecorView();
        // API26-29 fallback; also requests stable full-surface layout on newer OS.
        decor.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN
            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams p = getWindow().getAttributes();
            p.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(p);
        }
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                c.hide(WindowInsets.Type.systemBars());
            }
        }
        decor.requestApplyInsets();
    }
    @Override public void onCreate(Bundle state) {
        super.onCreate(state); // NativeActivity loads libemberfield before JNI callback.
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            int l=0,t=0,r=0,b=0;
            if (Build.VERSION.SDK_INT >= 28) {
                DisplayCutout cut = insets.getDisplayCutout();
                if (cut != null) {l=cut.getSafeInsetLeft();t=cut.getSafeInsetTop();r=cut.getSafeInsetRight();b=cut.getSafeInsetBottom();}
            }
            if (Build.VERSION.SDK_INT >= 29) {
                Insets g = insets.getMandatorySystemGestureInsets();
                l=Math.max(l,g.left);t=Math.max(t,g.top);r=Math.max(r,g.right);b=Math.max(b,g.bottom);
            }
            nativeSetInsets(l,t,r,b);
            return insets;
        });
        displays=(DisplayManager)getSystemService(DISPLAY_SERVICE);
        if (displays!=null) displays.registerDisplayListener(displayListener,new Handler(Looper.getMainLooper()));
        immersive();
    }
    @Override public void onBackPressed() { finish(); }
    @Override public void onDestroy() {
        if (displays!=null) displays.unregisterDisplayListener(displayListener);
        boolean done = isFinishing();
        super.onDestroy();
        // Each engine run gets a fresh process/event loop. Historical app data
        // remains untouched in the same sandbox; no other game mode is launched.
        if (done) android.os.Process.killProcess(android.os.Process.myPid());
    }
    @Override public void onResume() {super.onResume();resumed=true;immersive();getWindow().getDecorView().post(this::refreshPolicy);}
    @Override public void onPause() {resumed=false;refreshPolicy();super.onPause();}
    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        focused=focus;
        if (focus) getWindow().getDecorView().post(this::immersive);
        refreshPolicy();
    }
}
