//! Hands Android's own DNS servers to the transport, which reads them through JNI.
//!
//! Without this the transport cannot read the phone's nameservers, falls back to public
//! resolvers unreachable from where the phone is, and never finds the relay.
use std::{ffi::c_void, sync::Once};

use jni_sys as sys;

/// Called from `MainActivity.onCreate` with the app's Application Context.
///
/// # Safety
/// Called by the JVM with a valid `JNIEnv` and a `Context` local reference.
#[no_mangle]
pub unsafe extern "system" fn Java_dev_cursorbyok_mobile_MainActivity_installDns(
    env: *mut sys::JNIEnv,
    _this: sys::jobject,
    context: sys::jobject,
) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        let functions = &**env;
        let mut vm: *mut sys::JavaVM = std::ptr::null_mut();
        let Some(get_java_vm) = functions.GetJavaVM else {
            return;
        };
        if get_java_vm(env, &mut vm) != sys::JNI_OK || vm.is_null() {
            return;
        }
        // The transport reads the context from other threads for as long as it runs, so it
        // is kept rather than released with the local reference of this call.
        let Some(keep) = functions.NewGlobalRef else {
            return;
        };
        let kept = keep(env, context);
        if kept.is_null() {
            return;
        }
        remote_link::install_android_dns(vm.cast::<c_void>(), kept.cast::<c_void>());
    });
}