//! Pont avec Android. Le texte passe en octets UTF-8, car les chaînes de JNI
//! utilisent un UTF-8 modifié qui abîme les emojis.
use jni_sys::{jbyteArray, JNIEnv};

/// # Safety
/// `env` doit être le pointeur que la machine Java a passé à la fonction native.
pub unsafe fn to_java(env: *mut JNIEnv, bytes: &[u8]) -> jbyteArray {
    let len = bytes.len() as i32;
    unsafe {
        let array = ((**env).NewByteArray.unwrap())(env, len);
        if !array.is_null() {
            ((**env).SetByteArrayRegion.unwrap())(env, array, 0, len, bytes.as_ptr().cast());
        }
        array
    }
}

/// # Safety
/// `env` et `array` doivent venir de la machine Java, et `array` n'est pas nul.
pub unsafe fn from_java(env: *mut JNIEnv, array: jbyteArray) -> Vec<u8> {
    unsafe {
        let len = ((**env).GetArrayLength.unwrap())(env, array);
        let mut bytes = vec![0u8; len as usize];
        ((**env).GetByteArrayRegion.unwrap())(env, array, 0, len, bytes.as_mut_ptr().cast());
        bytes
    }
}

pub use jni_sys;

/// Les fonctions natives de la classe Kotlin `prust.Native`.
#[macro_export]
macro_rules! export_jni {
    () => {
        mod android_jni {
            use super::RUNTIME;
            use $crate::jni::jni_sys::{jbyteArray, jclass, jint, JNIEnv};
            use $crate::jni::{from_java, to_java};

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_state(env: *mut JNIEnv, _: jclass) -> jbyteArray {
                RUNTIME.with(|r| unsafe { to_java(env, r.borrow().json().as_bytes()) })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_saved(env: *mut JNIEnv, _: jclass) -> jbyteArray {
                RUNTIME.with(|r| unsafe { to_java(env, r.borrow().saved().as_bytes()) })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_click(_: *mut JNIEnv, _: jclass, id: jint) {
                RUNTIME.with(|r| r.borrow_mut().click(id as usize))
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_input(env: *mut JNIEnv, _: jclass, id: jint, text: jbyteArray) {
                let bytes = unsafe { from_java(env, text) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.input(id as usize)
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_start(_: *mut JNIEnv, _: jclass) {
                RUNTIME.with(|r| r.borrow_mut().start())
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_requests(env: *mut JNIEnv, _: jclass) -> jbyteArray {
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.take_requests();
                    unsafe { to_java(env, r.requests().as_bytes()) }
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_response(env: *mut JNIEnv, _: jclass, id: jint, status: jint, body: jbyteArray) {
                let bytes = unsafe { from_java(env, body) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.response(id as u32, status as u16)
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_link(env: *mut JNIEnv, _: jclass, text: jbyteArray) {
                let bytes = unsafe { from_java(env, text) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.link()
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_place(env: *mut JNIEnv, _: jclass) -> jbyteArray {
                RUNTIME.with(|r| unsafe { to_java(env, r.borrow().place().as_bytes()) })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_restore(env: *mut JNIEnv, _: jclass, text: jbyteArray) {
                let bytes = unsafe { from_java(env, text) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.restore()
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_picked(env: *mut JNIEnv, _: jclass, text: jbyteArray) {
                let bytes = unsafe { from_java(env, text) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.picked()
                })
            }
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn Java_prust_Native_load(env: *mut JNIEnv, _: jclass, text: jbyteArray) {
                let bytes = unsafe { from_java(env, text) };
                RUNTIME.with(|r| {
                    let mut r = r.borrow_mut();
                    r.input_buffer(bytes.len()).copy_from_slice(&bytes);
                    r.load()
                })
            }
        }
    };
}
