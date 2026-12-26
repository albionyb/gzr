package com.albionyb.gzr

/**
 * Spike JNI gzr: satu fungsi saja, UrlGate, dipanggil dari Kotlin.
 *
 * Ini belum dipakai Gz dan belum ada APK yang membawanya. Kontraknya:
 * hasil null artinya URL diblokir ATAU library gagal dimuat / error
 * di sisi native. Pemanggil harus memperlakukan null sebagai blokir
 * dan tetap memakai implementasi Kotlin sebagai fallback sampai
 * jalur Rust terbukti di app asli.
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

    /**
     * Native: urlgate::url_sanitize(raw, gamesDir).
     * Jangan panggil langsung; pakai [urlSanitizeOrNull].
     */
    external fun urlSanitize(raw: String, gamesDir: String): String?

    /**
     * Wrapper aman: mengembalikan null kalau library tidak termuat,
     * URL diblokir, atau panggilan native melempar error.
     */
    fun urlSanitizeOrNull(raw: String, gamesDir: String): String? {
        if (!loaded) return null
        return try {
            urlSanitize(raw, gamesDir)
        } catch (_: UnsatisfiedLinkError) {
            null
        }
    }
}
