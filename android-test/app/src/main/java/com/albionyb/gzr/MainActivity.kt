package com.albionyb.gzr

import android.app.Activity
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.text.InputType
import android.util.TypedValue
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.io.File

/**
 * Minimal Android test harness for gzr's native library (`libgzr.so`).
 * Zero AndroidX dependencies, zero network permissions.
 *
 * Verifies all 10 exported JNI functions from `GzrCore` on a real device
 * and provides a small input box to test `urlSanitizeOrNull` interactively.
 */
class MainActivity : Activity() {

    private fun dp(v: Int): Int =
        TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            v.toFloat(),
            resources.displayMetrics
        ).toInt()

    private data class Case(val name: String, val ok: Boolean, val detail: String)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val gamesDir = File(filesDir, "games").absolutePath
        val cases = runSelfTests(gamesDir)
        val passed = cases.count { it.ok }
        val total = cases.size

        val bg = Color.parseColor("#0B1626")
        val surface = Color.parseColor("#12263F")
        val text = Color.parseColor("#E6F6FF")
        val muted = Color.parseColor("#7FA6C2")
        val accent = Color.parseColor("#3FB7E8")
        val okCol = Color.parseColor("#3FD08A")
        val failCol = Color.parseColor("#F0505F")

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bg)
            setPadding(dp(16), dp(24), dp(16), dp(20))
        }

        val title = TextView(this).apply {
            this.text = "gzr JNI Test (arm64)"
            textSize = 22f
            setTypeface(null, Typeface.BOLD)
            setTextColor(text)
        }
        root.addView(title)

        val summary = TextView(this).apply {
            val status = if (GzrCore.loaded && passed == total) "ALL PASS" else "CHECK FAILURES"
            this.text = "libgzr.so loaded: ${GzrCore.loaded}  |  $passed/$total  ($status)"
            textSize = 14f
            setTypeface(Typeface.MONOSPACE, Typeface.BOLD)
            setTextColor(if (GzrCore.loaded && passed == total) okCol else failCol)
            setPadding(dp(12), dp(10), dp(12), dp(10))
            setBackgroundColor(surface)
        }
        root.addView(summary, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(12)
        })

        // Interactive URL sanitizer tester
        val label = TextView(this).apply {
            this.text = "Test urlSanitizeOrNull:"
            textSize = 13f
            setTextColor(muted)
        }
        root.addView(label, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(14)
        })

        val input = EditText(this).apply {
            hint = "http://example.com or javascript:alert(1)"
            setText("http://example.com/hello")
            setTextColor(text)
            setHintTextColor(muted)
            setBackgroundColor(surface)
            inputType = InputType.TYPE_TEXT_VARIATION_URI
            setSingleLine(true)
            setPadding(dp(12), dp(10), dp(12), dp(10))
        }
        root.addView(input, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(6)
        })

        val outText = TextView(this).apply {
            this.text = "Result: —"
            textSize = 13f
            setTypeface(Typeface.MONOSPACE, Typeface.NORMAL)
            setTextColor(accent)
        }

        val btn = Button(this).apply {
            this.text = "Run URL Check"
            setTextColor(bg)
            setBackgroundColor(accent)
            setOnClickListener {
                val raw = input.text?.toString() ?: ""
                val res = GzrCore.urlSanitizeOrNull(raw, gamesDir)
                outText.text = if (res == null) "Result: BLOCKED / null" else "Result: $res"
                outText.setTextColor(if (res == null) failCol else okCol)
            }
        }
        root.addView(btn, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(8)
        })
        root.addView(outText, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(6)
        })

        // Self-test log
        val logHeader = TextView(this).apply {
            this.text = "Self-test results:"
            textSize = 13f
            setTextColor(muted)
        }
        root.addView(logHeader, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(16)
        })

        val sb = StringBuilder()
        for (c in cases) {
            sb.append(if (c.ok) "[PASS] " else "[FAIL] ")
            sb.append(c.name)
            sb.append("\n       ")
            sb.append(c.detail)
            sb.append("\n\n")
        }

        val logView = TextView(this).apply {
            this.text = sb.toString().trimEnd()
            textSize = 12f
            setTypeface(Typeface.MONOSPACE, Typeface.NORMAL)
            setTextColor(text)
            setBackgroundColor(surface)
            setPadding(dp(12), dp(12), dp(12), dp(12))
        }
        root.addView(logView, LinearLayout.LayoutParams(-1, -2).apply {
            topMargin = dp(6)
        })

        setContentView(ScrollView(this).apply {
            setBackgroundColor(bg)
            addView(root)
        })
    }

    private fun runSelfTests(gamesDir: String): List<Case> {
        val list = mutableListOf<Case>()
        if (!GzrCore.loaded) {
            list += Case("System.loadLibrary(\"gzr\")", false, "libgzr.so failed to load")
            return list
        }
        list += Case("System.loadLibrary(\"gzr\")", true, "loaded OK")

        fun check(name: String, got: Any?, want: Any?) {
            list += Case(name, got == want, "got=$got  want=$want")
        }

        check(
            "urlSanitize https pass",
            GzrCore.urlSanitizeOrNull("https://gbf.wiki/Main_Page", gamesDir),
            "https://gbf.wiki/Main_Page"
        )
        check(
            "urlSanitize http upgrade",
            GzrCore.urlSanitizeOrNull("http://example.com/x", gamesDir),
            "https://example.com/x"
        )
        check(
            "urlSanitize block javascript:",
            GzrCore.urlSanitizeOrNull("javascript:alert(1)", gamesDir),
            null
        )
        check(
            "searchUrl duckduckgo",
            GzrCore.searchUrlOrNull("duckduckgo", "granblue raid")?.contains("duckduckgo.com"),
            true
        )
        check(
            "addressResolve bare host",
            GzrCore.addressResolveOrNull("example.com", "duckduckgo"),
            "https://example.com"
        )
        check(
            "adIsAllowed game host",
            GzrCore.adIsAllowedOrFalse("game.granbluefantasy.jp"),
            true
        )
        check(
            "adIsBlocked subdomain",
            GzrCore.adIsBlockedOrFalse("x.doubleclick.net", "example.com", "doubleclick.net\n"),
            true
        )
        check(
            "adIsBlocked allowlist override",
            GzrCore.adIsBlockedOrFalse("game.granbluefantasy.jp", "example.com", "granbluefantasy.jp\n"),
            false
        )
        check(
            "adCosmeticJs contains style id",
            GzrCore.adCosmeticJsOrNull()?.contains("gbf-adcss"),
            true
        )
        check(
            "l10nTr zh Settings",
            GzrCore.l10nTrOrFallback("zh", "Settings"),
            "设置"
        )
        check(
            "themeResolve Ocean accent",
            GzrCore.themeResolveOrZero(0L, "accent", 0L),
            0xFF3FB7E8L
        )
        check(
            "colorToHex",
            GzrCore.colorToHexOrNull(0xFF3FB7E8L),
            "#3FB7E8"
        )
        check(
            "parseHexColor valid",
            GzrCore.parseHexColorOrNull("#3fb7e8"),
            0xFF3FB7E8L
        )
        check(
            "parseHexColor invalid",
            GzrCore.parseHexColorOrNull("nope"),
            null
        )

        return list
    }
}
