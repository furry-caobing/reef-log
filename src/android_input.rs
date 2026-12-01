//! 安卓原生输入框桥接
//!
//! winit 0.29 的安卓后端没有实现 IME，egui 的 TextEdit 收不到软键盘输入。
//! 这里直接调用 Java 层弹一个原生对话框，把结果回传给 Rust。

#[cfg(target_os = "android")]
mod imp {
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::sync::Mutex;

    static SEQ: AtomicI32 = AtomicI32::new(1);
    static RESULT: Mutex<Vec<(i32, String)>> = Mutex::new(Vec::new());

    pub fn ask(title: &str, initial: &str, numeric: bool) -> i32 {
        let id = SEQ.fetch_add(1, Ordering::SeqCst);
        let raw = unsafe { jni::JavaVM::from_raw(ndk_context::android_context().vm().cast()) };
        let vm = match raw { Ok(v) => v, Err(_) => return id };
        if let Ok(mut env) = vm.attach_current_thread() {
            let r = (|| -> jni::errors::Result<()> {
                let ctx = ndk_context::android_context();
                let act = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
                let loader = env
                    .call_method(&act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
                    .l()?;
                let name = env.new_string("com.reeflab.yugang.MainActivity")?;
                let cls = env
                    .call_method(
                        &loader,
                        "loadClass",
                        "(Ljava/lang/String;)Ljava/lang/Class;",
                        &[jni::objects::JValue::Object(&name)],
                    )?
                    .l()?;
                let cls = jni::objects::JClass::from(cls);
                let t = env.new_string(title)?;
                let ini = env.new_string(initial)?;
                env.call_static_method(
                    &cls,
                    "showInput",
                    "(ILjava/lang/String;Ljava/lang/String;Z)V",
                    &[
                        jni::objects::JValue::Int(id),
                        jni::objects::JValue::Object(&t),
                        jni::objects::JValue::Object(&ini),
                        jni::objects::JValue::Bool(if numeric { 1 } else { 0 }),
                    ],
                )?;
                Ok(())
            })();
            let _ = r;
        }
        id
    }

    pub fn take_result() -> Option<(i32, String)> {
        RESULT.lock().ok().and_then(|mut v| {
            if v.is_empty() {
                None
            } else {
                Some(v.remove(0))
            }
        })
    }

    fn with_class(f: impl FnOnce(&mut jni::JNIEnv, &jni::objects::JClass) -> jni::errors::Result<()>) {
        let raw = unsafe { jni::JavaVM::from_raw(ndk_context::android_context().vm().cast()) };
        let vm_box: &'static jni::JavaVM = Box::leak(Box::new(match raw {
            Ok(v) => v,
            Err(_) => return,
        }));
        if let Ok(mut env) = vm_box.attach_current_thread() {
            let _ = (|| -> jni::errors::Result<()> {
                let ctx = ndk_context::android_context();
                let act = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
                let loader = env.call_method(&act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
                let name = env.new_string("com.reeflab.yugang.MainActivity")?;
                let cls = env.call_method(
                    &loader,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    &[jni::objects::JValue::Object(&name)],
                )?.l()?;
                let cls = jni::objects::JClass::from(cls);
                f(&mut env, &cls)
            })();
        }
    }

    pub fn save_json(json: &str) {
        with_class(|env, cls| {
            let s = env.new_string(json)?;
            env.call_static_method(cls, "saveJson", "(Ljava/lang/String;)V", &[jni::objects::JValue::Object(&s)])?;
            Ok(())
        });
    }

    pub fn open_json() {
        with_class(|env, cls| {
            env.call_static_method(cls, "openJson", "()V", &[])?;
            Ok(())
        });
    }

    pub fn push_result(id: i32, text: String) {
        if let Ok(mut v) = RESULT.lock() {
            v.push((id, text));
        }
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    pub fn ask(_t: &str, _i: &str, _n: bool) -> i32 {
        0
    }
    pub fn take_result() -> Option<(i32, String)> {
        None
    }
    pub fn save_json(_j: &str) {}
    pub fn open_json() {}
    pub fn push_result(_i: i32, _s: String) {}
}

pub use imp::*;
