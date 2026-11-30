package com.reeflab.yugang;

import android.app.NativeActivity;
import android.os.Build;
import android.os.Bundle;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

/**
 * 只做一件事：把系统的返回手势/返回键转交给 Rust。
 * 不接管的话，NativeActivity 会直接 finish，App 就退出了。
 */
public class MainActivity extends NativeActivity {
    // 关键：NativeActivity 自己是用 dlopen 加载 .so 的，没有注册进 ClassLoader，
    // 导致 native 方法解析不到符号（UnsatisfiedLinkError）。这里显式再 load 一次。
    static {
        System.loadLibrary("yugang_app");
    }

    private OnBackInvokedCallback backCb;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        if (Build.VERSION.SDK_INT >= 33) {
            backCb = new OnBackInvokedCallback() {
                @Override
                public void onBackInvoked() {
                    forwardBack();
                }
            };
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, backCb);
        }
    }

    @Override
    public void onBackPressed() {
        // Android 12 及以下走这里
        forwardBack();
    }

    /** 任何异常都不能让 App 崩，最坏情况退回系统默认行为 */
    private void forwardBack() {
        try {
            nativeBack();
        } catch (Throwable t) {
            // 忽略：交给系统处理
        }
    }

    private native void nativeBack();
}
