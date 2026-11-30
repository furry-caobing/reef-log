# 待办（下一轮从这里开始）

## 1. 左右滑页（真·两页并排推）

现在只是「内容从右边滑入 + 左边距收窄」，看起来像挤进来，不是滑动。

**做法**：`src/app.rs` 的 `fn ui()` 里，动画期间（`slide_dx() > 0`）不用 `Frame::inner_margin` 收窄，
改成把内容画在一个平移过的子 UI 里：

```rust
let dx = self.slide_dx(ctx);
let area = ui.max_rect();
if dx > 0.5 {
    ui.set_clip_rect(area);
    let child_rect = area.translate(egui::vec2(dx, 0.0));
    let mut child = ui.child_ui(child_rect, egui::Layout::top_down(egui::Align::LEFT));
    // 用 child 画内容（不滚动，280ms 内不需要）
} else {
    // 正常 ScrollArea 分支
}
```

要点：动画期间禁用滚动；`dx` 从 `+屏宽×0.35` 收到 0；返回时方向相反（`-`）。
`fn slide_dx` 在 `src/nav.rs` 底部，改成带方向的：

```rust
pub fn slide_dx(&self, ctx: &egui::Context) -> f32 {
    let t = (ctx.input(|i| i.time) - self.t0) as f32;
    if t >= 0.28 { return 0.0; }
    ctx.request_repaint();
    let k = 1.0 - (t / 0.28).clamp(0.0, 1.0);
    let dir = if self.back_dir { -1.0 } else { 1.0 };   // back 时从左边进
    140.0 * k * k * dir
}
```
新增字段 `back_dir: bool`，在 `back()` 里置 true、`go()/set_tab()` 里置 false。

## 2. Java 系统返回回调（预测性返回）

目标：让安卓自己画跟手箭头，替代现在自绘的那个。

**步骤**

1. 新建 `android/java/com/reeflab/yugang/MainActivity.java`：

```java
package com.reeflab.yugang;

import android.app.NativeActivity;
import android.os.Bundle;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

public class MainActivity extends NativeActivity {
    private OnBackInvokedCallback cb;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            cb = () -> {
                // 交给 Rust：设置一个全局标志，Rust 每帧检查
                nativeBack();
            };
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT, cb);
        }
    }

    @Override public void onBackPressed() {
        nativeBack();          // Android 12 及以下走这里
    }

    private native void nativeBack();   // 由 Rust 导出 JNI 符号
}
```

2. Rust 侧（`src/lib.rs`）导出：

```rust
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_reeflab_yugang_MainActivity_nativeBack(
    _env: *mut std::ffi::c_void, _thiz: *mut std::ffi::c_void,
) {
    crate::app::FLAG_BACK.store(true, std::sync::atomic::Ordering::SeqCst);
}
```
Rust 每帧在 `fn ui()` 开头 `swap(false)` 检查一次，为真就 `self.back(ctx)`。

3. 打包：
   - `javac -classpath android.jar -d out MainActivity.java`
   - `d8 --output dexout out/com/reeflab/yugang/*.class`
   - 把 `classes.dex` 塞进 APK（`pack.ps1` 里 zip 追加）
   - manifest 改：
     ```xml
     <application android:hasCode="true" android:enableOnBackInvokedCallback="true">
       <activity android:name="com.reeflab.yugang.MainActivity" ...>
         <meta-data android:name="android.app.lib_name" android:value="yugang_app"/>
     ```
   - `lib_name` 必须在 activity 上，`NativeActivity` 会用同名 `.so` 加载 `android_main`。

4. **风险**：`hasCode=true` + 自定义 Activity 一旦写错，App 起不来。出一个独立包，装不上就退回上一个版本。

## 3. 液态玻璃模糊

egui 拿不到背景像素，纯 UI 层做不了真模糊。两个方向：

- **便宜版**：底栏用真 alpha（`Color32::from_rgba_unmultiplied`）+ 顶部高光 + 底部青色内反光，视觉上接近 frosted。
- **真版**：给 egui_glow 写一个后处理 shader，先渲染内容到 FBO，再对底栏区域做高斯模糊。工作量大，且要改 eframe 的 paint callback。

## 4. 其它待补

- 计算器/设备编辑页里的 TextEdit 仍会抢走拖动（那两页内容短，暂时可接受）。
- 应用图标目前是单张 PNG 缩放的，正式发布可以换成自适应图标（adaptive icon）。
