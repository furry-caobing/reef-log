package com.reeflab.yugang;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.Context;
import android.os.Build;
import android.os.Bundle;
import android.text.InputType;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.content.Intent;
import android.net.Uri;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.ByteArrayOutputStream;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

/**
 * 只做三件事：
 *   1. 把系统返回交给 Rust
 *   2. 提供一个原生输入对话框（winit 的安卓后端没有软键盘支持，egui 的输入框收不到输入法）
 *   3. 把对话框结果回传给 Rust
 */
public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("yugang_app");
    }

    private static MainActivity inst;
    private OnBackInvokedCallback backCb;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        inst = this;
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
    protected void onDestroy() {
        if (inst == this) inst = null;
        super.onDestroy();
    }

    @Override
    public void onBackPressed() {
        forwardBack();
    }

    private void forwardBack() {
        try {
            nativeBack();
        } catch (Throwable t) {
            // 忽略
        }
    }

    /** Rust 调用：弹出一个原生输入框 */
    public static void showInput(final int id, final String title,
                                 final String initial, final boolean numeric) {
        final MainActivity a = inst;
        if (a == null) return;
        a.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    final EditText et = new EditText(a);
                    et.setText(initial == null ? "" : initial);
                    et.setSelection(et.getText().length());
                    et.setSingleLine(false);
                    et.setTextColor(0xFF111111);
                    et.setHintTextColor(0xFF888888);
                    et.setBackgroundColor(0xFFFFFFFF);
                    et.setInputType(numeric
                            ? (InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL)
                            : InputType.TYPE_CLASS_TEXT);

                    FrameLayout wrap = new FrameLayout(a);
                    int pad = (int) (16 * a.getResources().getDisplayMetrics().density);
                    wrap.setPadding(pad, pad / 2, pad, 0);
                    wrap.addView(et, new FrameLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT,
                            ViewGroup.LayoutParams.WRAP_CONTENT));
                    wrap.setBackgroundColor(0xFFFFFFFF);
                    wrap.setFocusable(true);
                    wrap.setFocusableInTouchMode(true);

                    AlertDialog.Builder b = new AlertDialog.Builder(a, android.R.style.Theme_DeviceDefault_Dialog_Alert);
                    if (title != null && title.length() > 0) b.setTitle(title);
                    b.setView(wrap);
                    b.setPositiveButton("确定", new android.content.DialogInterface.OnClickListener() {
                        @Override
                        public void onClick(android.content.DialogInterface d, int w) {
                            try {
                                nativeTextResult(id, et.getText().toString());
                            } catch (Throwable t) { }
                        }
                    });
                    b.setNegativeButton("取消", null);
                    AlertDialog dlg = b.create();
                    dlg.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
                    dlg.show();
                    et.requestFocus();
                    InputMethodManager imm = (InputMethodManager) a.getSystemService(Context.INPUT_METHOD_SERVICE);
                    if (imm != null) imm.showSoftInput(et, InputMethodManager.SHOW_IMPLICIT);
                } catch (Throwable t) {
                    // 任何异常都不能让 App 崩
                }
            }
        });
    }

    // ---- 系统文件选择器（导出/导入）----
    private static final int REQ_SAVE = 1001;
    private static final int REQ_OPEN = 1002;
    private static String pendingJson = null;

    public static void saveJson(final String json) {
        final MainActivity a = inst;
        if (a == null) return;
        pendingJson = json;
        a.runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("application/json");
                    i.putExtra(Intent.EXTRA_TITLE, "reef-backup.json");
                    a.startActivityForResult(i, REQ_SAVE);
                } catch (Throwable t) { }
            }
        });
    }

    public static void openJson() {
        final MainActivity a = inst;
        if (a == null) return;
        a.runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("*/*");
                    a.startActivityForResult(i, REQ_OPEN);
                } catch (Throwable t) { }
            }
        });
    }

    @Override
    protected void onActivityResult(int req, int res, Intent data) {
        super.onActivityResult(req, res, data);
        if (res != RESULT_OK || data == null) return;
        Uri uri = data.getData();
        if (uri == null) return;
        try {
            if (req == REQ_SAVE) {
                OutputStream os = getContentResolver().openOutputStream(uri);
                os.write(pendingJson.getBytes("UTF-8"));
                os.flush();
                os.close();
                pendingJson = null;
            } else if (req == REQ_OPEN) {
                InputStream is = getContentResolver().openInputStream(uri);
                ByteArrayOutputStream bo = new ByteArrayOutputStream();
                byte[] b = new byte[8192];
                int n;
                while ((n = is.read(b)) > 0) bo.write(b, 0, n);
                is.close();
                nativeImport(bo.toString("UTF-8"));
            }
        } catch (Throwable t) { }
    }

    private native void nativeBack();

    private static native void nativeImport(String json);

    private static native void nativeTextResult(int id, String text);
}
