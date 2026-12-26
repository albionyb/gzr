//! Hand-written JNI FFI for the Android spike. No jni crate, no
//! external crate at all, matching the rest of gzr.
//!
//! Kotlin side is `android/GzrCore.kt` (object `GzrCore` in package
//! `com.albionyb.gzr`). Exposed functions:
//!   - `urlSanitize(raw, gamesDir): String?`
//!   - `searchUrl(engineId, query): String?`
//!   - `addressResolve(input, engineId): String?`
//!   - `adIsAllowed(host): Boolean`
//!   - `adIsBlocked(host, pageHost, blocklistText): Boolean`
//!   - `adCosmeticJs(): String?`
//!   - `l10nTr(lang, text): String?`
//!   - `themeResolve(presetIndex, key, overrideColor): Long`
//!   - `colorToHex(argb): String?`
//!   - `parseHexColor(input): Long` (`0` = invalid)
//!
//! Strings cross the boundary as UTF-16 (`GetStringChars` /
//! `NewString`), not modified UTF-8, so there is no MUTF-8 decoding
//! edge case to get wrong. Orphan surrogates fail UTF-16 decoding
//! and return null/false/0 instead of crashing.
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
/// JNI jboolean (`unsigned char`: 0 = false, 1 = true).
pub type JBoolean = u8;
/// JNI jlong (`int64_t`).
pub type JLong = i64;

const IDX_NEW_STRING: usize = 163;
const IDX_GET_STRING_LENGTH: usize = 164;
const IDX_GET_STRING_CHARS: usize = 165;
const IDX_RELEASE_STRING_CHARS: usize = 166;

/// Upper bound on UTF-16 units accepted from Kotlin for short strings.
const MAX_UNITS: i32 = 65_536;
/// Upper bound on UTF-16 units accepted for blocklist text passed via JNI.
const MAX_BLOCKLIST_UNITS: i32 = 4_194_304;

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

/// Copy a Java string into a Rust String via UTF-16 with an upper bound.
fn read_jstring_capped(env: JNIEnv, s: JString, max_units: i32) -> Option<String> {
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
    if !(0..=max_units).contains(&len) {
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

fn read_jstring(env: JNIEnv, s: JString) -> Option<String> {
    read_jstring_capped(env, s, MAX_UNITS)
}

/// Build a Java string from a Rust string via UTF-16.
/// Returns null if NewString is unavailable or fails.
fn new_jstring(env: JNIEnv, text: &str) -> JString {
    if env.is_null() {
        return ptr::null_mut();
    }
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

fn catch_ptr(f: impl FnOnce() -> JString) -> JString {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => ptr::null_mut(),
    }
}

fn catch_bool(f: impl FnOnce() -> bool) -> JBoolean {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(true) => 1,
        _ => 0,
    }
}

fn catch_long(f: impl FnOnce() -> JLong) -> JLong {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(_) => 0,
    }
}

/// JNI entry: `external fun urlSanitize(raw: String, gamesDir: String): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_urlSanitize(
    env: JNIEnv,
    _this: JObject,
    raw: JString,
    games_dir: JString,
) -> JString {
    catch_ptr(|| {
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
    })
}

/// JNI entry: `external fun searchUrl(engineId: String, query: String): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_searchUrl(
    env: JNIEnv,
    _this: JObject,
    engine_id: JString,
    query: JString,
) -> JString {
    catch_ptr(|| {
        let engine_id = match read_jstring(env, engine_id) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        let query = match read_jstring(env, query) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        new_jstring(env, &crate::search::search_url(&engine_id, &query))
    })
}

/// JNI entry: `external fun addressResolve(input: String, engineId: String): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_addressResolve(
    env: JNIEnv,
    _this: JObject,
    input: JString,
    engine_id: JString,
) -> JString {
    catch_ptr(|| {
        let input = match read_jstring(env, input) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        let engine_id = match read_jstring(env, engine_id) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        match crate::search::address_resolve(&input, &engine_id) {
            Some(resolved) => new_jstring(env, &resolved),
            None => ptr::null_mut(),
        }
    })
}

/// JNI entry: `external fun adIsAllowed(host: String): Boolean`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_adIsAllowed(
    env: JNIEnv,
    _this: JObject,
    host: JString,
) -> JBoolean {
    catch_bool(|| match read_jstring(env, host) {
        Some(h) => crate::adblock::ad_is_allowed(&h),
        None => false,
    })
}

/// JNI entry: `external fun adIsBlocked(host: String, pageHost: String, blocklistText: String): Boolean`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_adIsBlocked(
    env: JNIEnv,
    _this: JObject,
    host: JString,
    page_host: JString,
    blocklist_text: JString,
) -> JBoolean {
    catch_bool(|| {
        let host = match read_jstring(env, host) {
            Some(v) => v,
            None => return false,
        };
        let page_host = match read_jstring(env, page_host) {
            Some(v) => v,
            None => return false,
        };
        let blocklist = match read_jstring_capped(env, blocklist_text, MAX_BLOCKLIST_UNITS) {
            Some(v) => v,
            None => return false,
        };
        let domains = crate::adblock::ad_parse_blocklist(&blocklist);
        crate::adblock::ad_is_blocked(&host, &page_host, &domains)
    })
}

/// JNI entry: `external fun adCosmeticJs(): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_adCosmeticJs(
    env: JNIEnv,
    _this: JObject,
) -> JString {
    catch_ptr(|| new_jstring(env, &crate::adblock::ad_cosmetic_js()))
}

/// JNI entry: `external fun l10nTr(lang: String, text: String): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_l10nTr(
    env: JNIEnv,
    _this: JObject,
    lang: JString,
    text: JString,
) -> JString {
    catch_ptr(|| {
        let lang = match read_jstring(env, lang) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        let text = match read_jstring(env, text) {
            Some(v) => v,
            None => return ptr::null_mut(),
        };
        new_jstring(env, &crate::l10n::l10n_tr(&lang, &text))
    })
}

/// JNI entry: `external fun themeResolve(presetIndex: Long, key: String, overrideColor: Long): Long`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_themeResolve(
    env: JNIEnv,
    _this: JObject,
    preset_index: JLong,
    key: JString,
    override_color: JLong,
) -> JLong {
    catch_long(|| {
        let key = match read_jstring(env, key) {
            Some(v) => v,
            None => return 0,
        };
        crate::theme::theme_resolve(preset_index, &key, override_color)
    })
}

/// JNI entry: `external fun colorToHex(argb: Long): String?`
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_colorToHex(
    env: JNIEnv,
    _this: JObject,
    argb: JLong,
) -> JString {
    catch_ptr(|| new_jstring(env, &crate::color::argb_to_hex(argb)))
}

/// JNI entry: `external fun parseHexColor(input: String): Long`
/// Returns opaque ARGB `0xFFRRGGBB` as a positive `Long`, or `0` if invalid.
#[no_mangle]
pub extern "C" fn Java_com_albionyb_gzr_GzrCore_parseHexColor(
    env: JNIEnv,
    _this: JObject,
    input: JString,
) -> JLong {
    catch_long(|| match read_jstring(env, input) {
        Some(s) => crate::color::parse_hex_color(&s).unwrap_or(0),
        None => 0,
    })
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

    fn reset_counters() {
        GET_CHARS_CALLS.with(|c| c.set(0));
        RELEASE_CHARS_CALLS.with(|c| c.set(0));
        CREATED.with(|c| c.borrow_mut().clear());
    }

    fn assert_balanced() {
        let gets = GET_CHARS_CALLS.with(|c| c.get());
        let releases = RELEASE_CHARS_CALLS.with(|c| c.get());
        assert_eq!(gets, releases, "GetStringChars/ReleaseStringChars unbalanced");
    }

    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    fn mock_str(opt: Option<Vec<u16>>) -> (Option<Box<MockString>>, JString) {
        let boxed = opt.map(|u| Box::new(MockString { units: u }));
        let ptr = boxed
            .as_ref()
            .map(|b| &**b as *const MockString as JString)
            .unwrap_or(ptr::null_mut());
        (boxed, ptr)
    }

    fn read_result(result: JString) -> Option<String> {
        if result.is_null() {
            None
        } else {
            // SAFETY: result is a MockString created by mock_new_string.
            let created = unsafe { &*(result as *const MockString) };
            Some(String::from_utf16(&created.units).expect("result is valid UTF-16"))
        }
    }

    fn call(raw: Option<Vec<u16>>, games_dir: Option<Vec<u16>>) -> Option<String> {
        reset_counters();
        let (_rb, rp) = mock_str(raw);
        let (_gb, gp) = mock_str(games_dir);
        let mut mock = MockEnv::new();
        let result = Java_com_albionyb_gzr_GzrCore_urlSanitize(mock.env(), ptr::null_mut(), rp, gp);
        assert_balanced();
        read_result(result)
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

    #[test]
    fn jni_search_and_address_resolve() {
        reset_counters();
        let (_eb, ep) = mock_str(Some(units("duckduckgo")));
        let (_qb, qp) = mock_str(Some(units("granblue raid")));
        let mut mock = MockEnv::new();
        let s = Java_com_albionyb_gzr_GzrCore_searchUrl(mock.env(), ptr::null_mut(), ep, qp);
        assert_balanced();
        assert_eq!(
            read_result(s),
            Some(crate::search::search_url("duckduckgo", "granblue raid"))
        );

        reset_counters();
        let (_ib, ip) = mock_str(Some(units("example.com")));
        let (_eb2, ep2) = mock_str(Some(units("duckduckgo")));
        let r = Java_com_albionyb_gzr_GzrCore_addressResolve(mock.env(), ptr::null_mut(), ip, ep2);
        assert_balanced();
        assert_eq!(read_result(r), Some("https://example.com".to_string()));
    }

    #[test]
    fn jni_adblock_entries() {
        reset_counters();
        let mut mock = MockEnv::new();
        let (_hb, hp) = mock_str(Some(units("game.granbluefantasy.jp")));
        assert_eq!(
            Java_com_albionyb_gzr_GzrCore_adIsAllowed(mock.env(), ptr::null_mut(), hp),
            1
        );
        assert_balanced();

        reset_counters();
        let (_h2b, h2p) = mock_str(Some(units("x.doubleclick.net")));
        let (_pb, pp) = mock_str(Some(units("example.com")));
        let (_blb, blp) = mock_str(Some(units("doubleclick.net\n")));
        assert_eq!(
            Java_com_albionyb_gzr_GzrCore_adIsBlocked(mock.env(), ptr::null_mut(), h2p, pp, blp),
            1
        );
        assert_balanced();

        reset_counters();
        let js = Java_com_albionyb_gzr_GzrCore_adCosmeticJs(mock.env(), ptr::null_mut());
        assert_balanced();
        assert!(read_result(js).unwrap().contains("gbf-adcss"));
    }

    #[test]
    fn jni_l10n_theme_and_color() {
        reset_counters();
        let mut mock = MockEnv::new();
        let (_lb, lp) = mock_str(Some(units("zh")));
        let (_tb, tp) = mock_str(Some(units("Settings")));
        let tr = Java_com_albionyb_gzr_GzrCore_l10nTr(mock.env(), ptr::null_mut(), lp, tp);
        assert_balanced();
        assert_eq!(read_result(tr), Some("设置".to_string()));

        reset_counters();
        let (_kb, kp) = mock_str(Some(units("accent")));
        let col = Java_com_albionyb_gzr_GzrCore_themeResolve(mock.env(), ptr::null_mut(), 0, kp, 0);
        assert_balanced();
        assert_eq!(col, 0xFF3FB7E8);

        reset_counters();
        let hx = Java_com_albionyb_gzr_GzrCore_colorToHex(mock.env(), ptr::null_mut(), 0xFF3FB7E8);
        assert_balanced();
        assert_eq!(read_result(hx), Some("#3FB7E8".to_string()));

        reset_counters();
        let (_cb, cp) = mock_str(Some(units("#3fb7e8")));
        let parsed = Java_com_albionyb_gzr_GzrCore_parseHexColor(mock.env(), ptr::null_mut(), cp);
        assert_balanced();
        assert_eq!(parsed, 0xFF3FB7E8);

        reset_counters();
        let (_badb, badp) = mock_str(Some(units("not-a-color")));
        let bad = Java_com_albionyb_gzr_GzrCore_parseHexColor(mock.env(), ptr::null_mut(), badp);
        assert_balanced();
        assert_eq!(bad, 0);
    }
}
