package com.albionyb.gzr

/**
 * Stub JNI gzr: jembatan Kotlin -> Rust (`libgzr.so`) untuk fungsi inti
 * tanpa dependensi crate `jni`.
 *
 * Semua wrapper `*OrNull` / `*OrFallback` menangkap kegagalan load
 * library maupun `UnsatisfiedLinkError` sehingga implementasi Kotlin
 * tetap bisa dipakai sebagai fallback sampai jalur Rust terbukti di APK.
 */
object GzrCore {

    /** True kalau libgzr.so berhasil dimuat. */
    val loaded: Boolean = try {
        System.loadLibrary("gzr")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    } catch (_: SecurityException) {
        false
    }

    // --- Raw JNI declarations (pakai wrapper aman di bawah) ---

    external fun urlSanitize(raw: String, gamesDir: String): String?
    external fun searchUrl(engineId: String, query: String): String?
    external fun addressResolve(input: String, engineId: String): String?
    external fun adIsAllowed(host: String): Boolean
    external fun adIsBlocked(host: String, pageHost: String, blocklistText: String): Boolean
    external fun adCosmeticJs(): String?
    external fun l10nTr(lang: String, text: String): String?
    external fun themeResolve(presetIndex: Long, key: String, overrideColor: Long): Long
    external fun colorToHex(argb: Long): String?
    external fun parseHexColor(input: String): Long

    // --- Safe Kotlin wrappers ---

    fun urlSanitizeOrNull(raw: String, gamesDir: String): String? {
        if (!loaded) return null
        return try {
            urlSanitize(raw, gamesDir)
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }

    fun searchUrlOrNull(engineId: String, query: String): String? {
        if (!loaded) return null
        return try {
            searchUrl(engineId, query)
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }

    fun addressResolveOrNull(input: String, engineId: String): String? {
        if (!loaded) return null
        return try {
            addressResolve(input, engineId)
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }

    fun adIsAllowedOrFalse(host: String): Boolean {
        if (!loaded) return false
        return try {
            adIsAllowed(host)
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    fun adIsBlockedOrFalse(host: String, pageHost: String, blocklistText: String): Boolean {
        if (!loaded) return false
        return try {
            adIsBlocked(host, pageHost, blocklistText)
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    fun adCosmeticJsOrNull(): String? {
        if (!loaded) return null
        return try {
            adCosmeticJs()
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }

    fun l10nTrOrFallback(lang: String, text: String): String {
        if (!loaded) return text
        return try {
            l10nTr(lang, text) ?: text
        } catch (_: UnsatisfiedLinkError) {
            text
        }
    }

    fun themeResolveOrZero(presetIndex: Long, key: String, overrideColor: Long): Long {
        if (!loaded) return 0L
        return try {
            themeResolve(presetIndex, key, overrideColor)
        } catch (_: UnsatisfiedLinkError) {
            0L
        }
    }

    fun colorToHexOrNull(argb: Long): String? {
        if (!loaded) return null
        return try {
            colorToHex(argb)
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }

    /** Returns opaque ARGB `0xFFRRGGBB` as a positive Long, or `null` if invalid or unavailable. */
    fun parseHexColorOrNull(input: String): Long? {
        if (!loaded) return null
        return try {
            val v = parseHexColor(input)
            if (v == 0L) null else v
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }
}
