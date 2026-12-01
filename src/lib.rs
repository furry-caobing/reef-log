pub mod android_input;
pub mod app;
pub mod calendar;
pub mod journal;
pub mod nav;
pub mod settings;
pub mod calc;
pub mod catalog;
pub mod device;
pub mod devices;
pub mod life;
pub mod model;
pub mod params;
pub mod plan;
pub mod theme;
pub mod water;
pub mod widgets;

use app::App;

pub fn run() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([393.0, 860.0])
            .with_min_inner_size([360.0, 640.0])
            .with_title("礁石日志"),
        ..Default::default()
    };
    eframe::run_native("礁石日志", opts, Box::new(|cc| Box::new(App::new(cc))))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.ui(ctx, frame);
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.store.save(storage);
    }

}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    let mut data_ok = false;
    if let Some(p) = app.internal_data_path() {
        data_ok = DATA_DIR.set(p).is_ok() || DATA_DIR.get().is_some();
    }
    if let Some(p) = app.external_data_path() {
        let _ = EXPORT_DIR.set(p);
    }
    if !data_ok {
        if let Some(p) = app.external_data_path() {
            let _ = DATA_DIR.set(p);
        }
    }
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let mut options = eframe::NativeOptions::default();
    options.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));
    let _ = eframe::run_native("礁石日志", options, Box::new(|cc| Box::new(App::new(cc))));
}
/// 安卓返回手势 / 返回键，由 Java 层转过来
#[cfg(target_os = "android")]
pub static BACK_REQ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 保存一份 egui Context，JNI 回调里用它唤醒界面
#[cfg(target_os = "android")]
pub static CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_reeflab_yugang_MainActivity_nativeBack(
    _env: *mut std::ffi::c_void,
    _this: *mut std::ffi::c_void,
) {
    BACK_REQ.store(true, std::sync::atomic::Ordering::SeqCst);
    // 关键：界面空闲时不会重绘，必须主动叫醒，否则要等用户下一次触摸才生效
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_reeflab_yugang_MainActivity_nativeTextResult(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    id: jni::sys::jint,
    text: jni::objects::JString,
) {
    let s: String = env.get_string(&text).map(|j| j.into()).unwrap_or_default();
    crate::android_input::push_result(id, s);
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}
fn ensure_data_dir() {
    if DATA_DIR.get().is_some() {
        return;
    }

    let _ = DATA_DIR.set(std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
}

pub static DATA_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub static IMPORT_QUEUE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_reeflab_yugang_MainActivity_nativeImport(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    text: jni::objects::JString,
) {
    let s: String = env.get_string(&text).map(|j| j.into()).unwrap_or_default();
    if let Ok(mut q) = IMPORT_QUEUE.lock() {
        q.push(s);
    }
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

pub static EXPORT_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
