//! Hand-written JNI FFI for the Android spike. No jni crate, no
//! external crate at all, matching the rest of gzr.
//!
//! Surface: exactly one function, UrlGate, string in and string out.
//! Kotlin side is `android/GzrCore.kt` (object `GzrCore` in package
//! `com.albionyb.gzr`). A null return means blocked or error; the
//! Kotlin wrapper treats both as blocked and Kotlin stays the
//! fallback until this path is proven inside a real APK.
//!
//! Strings cross the boundary as UTF-16 (`GetStringChars` /
//! `NewString`), not modified UTF-8, so there is no MUTF-8 decoding
//! edge case to get wrong. Orphan surrogates fail UTF-16 decoding
//! and return null instead of crashing.
//!
//! Vtable indices verified 2026-12-27 against the real jni.h from
//! Android NDK r28c (28.2.13676358),
//! toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include/jni.h,
//! struct JNINativeInterface, 233 entries:
//!   NewString          163
//!   GetStringLength    164
//!   GetStringChars     165
//!   ReleaseStringChars 166
//! Sanity anchors from the same parse: GetVersion 4, FindClass 6,
//! ExceptionCheck 228, last entry GetObjectRefType 232.

use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

/// JNIEnv* in C: pointer to a pointer to the JNINativeInterface
/// vtable. We only ever read function pointers out of the vtable.
pub type JNIEnv = *mut *const c_void;
/// jobject / jstring: opaque pointers owned by the JVM.
pub type JObject = *mut c_void;
pub type JString = *mut c_void;

const IDX_NEW_STRING: usize = 163;
const IDX_GET_STRING_LENGTH: usize = 164;
const IDX_GET_STRING_CHARS: usize = 165;
const IDX_RELEASE_STRING_CHARS: usize = 166;

/// Upper bound on UTF-16 units accepted from Kotlin. A URL or a
/// games folder path longer than this is blocked, not allocated.
const MAX_UNITS: i32 = 65_536;

type NewStringFn = unsafe extern "C" fn(JNIEnv, *const u16, i32) -> JString;
type GetStringLengthFn = unsafe extern "C" fn(JNIEnv, JString) -> i32;
type GetStringCharsFn = unsafe extern "C" fn(JNIEnv, JString, *mut u8) -> *const u16;
type ReleaseStringCharsFn = unsafe extern "C" fn(JNIEnv, JString, *const u16);

/// Read one function pointer out of the JNI vtable.
///
/// # Safety
/// `env` must be a valid JNIEnv* from the JVM (or a mock with the
/// same layout in tests), and `T` must be the exact function type
/// jni.h declares at `index`.
unsafe fn vtable_fn<T: Copy>(env: JNIEnv, index: usize) -> Option<T> {
    if env.is_null() {
        return None;
    }
    let vtable = *env as *const *const c_void;
    if vtable.is_null() {
        return None;
    }
    let slot = *vtable.add(index);
    if slot.is_null() {
        return None;
    }
    // Function pointers and data pointers are the same size on every
    // target this spike builds for (x86_64 host, aarch64 Android).
    Some(std::mem::transmute_copy::<*const c_void, T>(&slot))
}

/// Copy a Java string into a Rust String via UTF-16.
///
/// Returns None for a null string, a null chars pointer, an
/// over-long string, or invalid UTF-16 (orphan surrogate). Every
/// successful GetStringChars is paired with ReleaseStringChars,
/// including on the decode-error path, because the units are copied
/// out and released before decoding.
fn read_jstring(env: JNIEnv, s: JString) -> Option<String> {
    if s.is_null() {
        return None;
    }
    // SAFETY: env validity is the caller's contract, checked for
    // null in vtable_fn; indices and types match jni.h above.
    let (get_length, get_chars, release_chars) = unsafe {
        (
            vtable_fn::<GetStringLengthFn>(env, IDX_GET_STRING_LENGTH)?,
            vtable_fn::<GetStringCharsFn>(env, IDX_GET_STRING_CHARS)?,
            vtable_fn::<ReleaseStringCharsFn>(env, IDX_RELEASE_STRING_CHARS)?,
        )
    };
    // SAFETY: s is a non-null jstring from the JVM.
    let len = unsafe { get_length(env, s) };
    if !(0..=MAX_UNITS).contains(&len) {
        return None;
    }
    // SAFETY: s is a non-null jstring; isCopy may be null per JNI.
    let chars = unsafe { get_chars(env, s, ptr::null_mut()) };
    if chars.is_null() {
        return None;
    }
    // SAFETY: chars points to len UTF-16 units owned by the JVM
    // until ReleaseStringChars below.
    let units: Vec<u16> = unsafe { std::slice::from_raw_parts(chars, len as usize) }.to_vec();
    // SAFETY: pairing the successful GetStringChars above, exactly
    // once, with the same string and pointer.
    unsafe { release_chars(env, s, chars) };
    String::from_utf16(&units).ok()
}

/// Build a Java string from a Rust string via UTF-16.
/// Returns null if NewString is unavailable or fails.
fn new_jstring(env: JNIEnv, text: &str) -> JString {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() > i32::MAX as usize {
        return ptr::null_mut();
    }
    // SAFETY: env validity is the caller's contract; index and type
    // match jni.h above.
    let new_string = match unsafe { vtable_fn::<NewStringFn>(env, IDX_NEW_STRING) } {
        Some(f) => f,
        None => return ptr::null_mut(),
    };
    // SAFETY: units is a valid UTF-16 buffer of the given length.
    unsafe { new_string(env, units.as_ptr(), units.len() as i32) }
}

fn url_sanitize_jni(env: JNIEnv, raw: JString, games_dir: JString) -> JString {
    if env.is_null() {
        return ptr::null_mut();
    }
    let raw = match read_jstring(env, raw) {
        Some(v) => v,
        None => return ptr::null_mut(),
    };
    let games_dir = match read_jstring(env, games_dir) {
        Some(v) => v,
        None => return ptr::null_mut(),
    };
    match crate::urlgate::url_sanitize(&raw, &games_dir) {
        Some(url) => new_jstring(env, &url),
        None => ptr::null_mut(),
    }
}

/// JNI entry for Kotlin `object GzrCore` in `com.albionyb.gzr`:
/// `external fun urlSanitize(raw: String, gamesDir: String): String?`
///
/// Instance method on the singleton, so the second argument is the
/// GzrCore instance (jobject), not a jclass. Null return means the
/// URL is blocked or anything on this side failed. A panic is
/// caught here and also becomes null; nothing unwinds across JNI.
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_urlSanitize(
    env: JNIEnv,
    _this: JObject,
    raw: JString,
    games_dir: JString,
) -> JString {
    match catch_unwind(AssertUnwindSafe(|| url_sanitize_jni(env, raw, games_dir))) {
        Ok(result) => result,
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// Mock Java string: just its UTF-16 units, boxed so the
    /// jstring pointer stays valid for the whole call.
    struct MockString {
        units: Vec<u16>,
    }

    thread_local! {
        static GET_CHARS_CALLS: Cell<usize> = const { Cell::new(0) };
        static RELEASE_CHARS_CALLS: Cell<usize> = const { Cell::new(0) };
        static CREATED: RefCell<Vec<Box<MockString>>> = const { RefCell::new(Vec::new()) };
    }

    unsafe extern "C" fn mock_get_string_length(_env: JNIEnv, s: JString) -> i32 {
        // SAFETY: tests only pass MockString pointers here.
        let mock = unsafe { &*(s as *const MockString) };
        mock.units.len() as i32
    }

    unsafe extern "C" fn mock_get_string_chars(
        _env: JNIEnv,
        s: JString,
        is_copy: *mut u8,
    ) -> *const u16 {
        GET_CHARS_CALLS.with(|c| c.set(c.get() + 1));
        if !is_copy.is_null() {
            // SAFETY: caller gave a writable jboolean*.
            unsafe { *is_copy = 1 };
        }
        // SAFETY: tests only pass MockString pointers here.
        let mock = unsafe { &*(s as *const MockString) };
        mock.units.as_ptr()
    }

    unsafe extern "C" fn mock_release_string_chars(_env: JNIEnv, s: JString, chars: *const u16) {
        RELEASE_CHARS_CALLS.with(|c| c.set(c.get() + 1));
        // SAFETY: tests only pass MockString pointers here.
        let mock = unsafe { &*(s as *const MockString) };
        assert_eq!(chars, mock.units.as_ptr(), "release with wrong pointer");
    }

    unsafe extern "C" fn mock_new_string(_env: JNIEnv, chars: *const u16, len: i32) -> JString {
        // SAFETY: jni.rs passes a valid UTF-16 buffer and length.
        let units = unsafe { std::slice::from_raw_parts(chars, len as usize) }.to_vec();
        let boxed = Box::new(MockString { units });
        let ptr = &*boxed as *const MockString as JString;
        CREATED.with(|c| c.borrow_mut().push(boxed));
        ptr
    }

    /// Mock JNIEnv with a 233-slot vtable, function pointers at the
    /// same indices as the real jni.h.
    struct MockEnv {
        _vtable: Vec<*const c_void>,
        env_storage: *const c_void,
    }

    impl MockEnv {
        fn new() -> Self {
            let mut vtable: Vec<*const c_void> = vec![ptr::null(); 233];
            vtable[IDX_NEW_STRING] = mock_new_string as *const c_void;
            vtable[IDX_GET_STRING_LENGTH] = mock_get_string_length as *const c_void;
            vtable[IDX_GET_STRING_CHARS] = mock_get_string_chars as *const c_void;
            vtable[IDX_RELEASE_STRING_CHARS] = mock_release_string_chars as *const c_void;
            // The Vec heap buffer does not move when MockEnv moves.
            let env_storage = vtable.as_ptr() as *const c_void;
            MockEnv {
                _vtable: vtable,
                env_storage,
            }
        }

        fn env(&mut self) -> JNIEnv {
            &mut self.env_storage as *mut *const c_void
        }
    }

    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Call the exported JNI function against the mock. Asserts
    /// GetStringChars/ReleaseStringChars balance on every case.
    fn call(raw: Option<Vec<u16>>, games_dir: Option<Vec<u16>>) -> Option<String> {
        GET_CHARS_CALLS.with(|c| c.set(0));
        RELEASE_CHARS_CALLS.with(|c| c.set(0));
        CREATED.with(|c| c.borrow_mut().clear());

        let raw_box = raw.map(|u| Box::new(MockString { units: u }));
        let games_box = games_dir.map(|u| Box::new(MockString { units: u }));
        let raw_ptr = raw_box
            .as_ref()
            .map(|b| &**b as *const MockString as JString)
            .unwrap_or(ptr::null_mut());
        let games_ptr = games_box
            .as_ref()
            .map(|b| &**b as *const MockString as JString)
            .unwrap_or(ptr::null_mut());

        let mut mock = MockEnv::new();
        let result = Java_com_albionyb_gzr_GzrCore_urlSanitize(
            mock.env(),
            ptr::null_mut(),
            raw_ptr,
            games_ptr,
        );

        let gets = GET_CHARS_CALLS.with(|c| c.get());
        let releases = RELEASE_CHARS_CALLS.with(|c| c.get());
        assert_eq!(gets, releases, "GetStringChars/ReleaseStringChars unbalanced");

        if result.is_null() {
            None
        } else {
            // SAFETY: result is a MockString created by mock_new_string.
            let created = unsafe { &*(result as *const MockString) };
            Some(String::from_utf16(&created.units).expect("result is valid UTF-16"))
        }
    }

    const GAMES: &str = "/data/data/com.albionyb.gzr/files/games";

    #[test]
    fn jni_https_passes_through() {
        let url = "https://gbf.wiki/Main_Page";
        assert_eq!(
            call(Some(units(url)), Some(units(GAMES))),
            Some(url.to_string())
        );
    }

    #[test]
    fn jni_javascript_is_blocked() {
        assert_eq!(
            call(Some(units("javascript:alert(1)")), Some(units(GAMES))),
            None
        );
    }

    #[test]
    fn jni_http_is_upgraded() {
        assert_eq!(
            call(Some(units("http://example.com/x")), Some(units(GAMES))),
            Some("https://example.com/x".to_string())
        );
    }

    #[test]
    fn jni_null_input_is_null() {
        assert_eq!(call(None, Some(units(GAMES))), None);
        assert_eq!(call(Some(units("https://example.com")), None), None);
    }

    #[test]
    fn jni_orphan_surrogate_is_null() {
        let mut raw = units("https://example.com/");
        raw.push(0xD800); // lone high surrogate, invalid UTF-16
        assert_eq!(call(Some(raw), Some(units(GAMES))), None);
    }

    #[test]
    fn jni_null_env_is_null() {
        let raw_box = Box::new(MockString {
            units: units("https://example.com"),
        });
        let result = Java_com_albionyb_gzr_GzrCore_urlSanitize(
            ptr::null_mut(),
            ptr::null_mut(),
            &*raw_box as *const MockString as JString,
            ptr::null_mut(),
        );
        assert!(result.is_null());
    }
}
