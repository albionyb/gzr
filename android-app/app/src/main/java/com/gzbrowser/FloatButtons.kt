package com.gzbrowser

import android.content.SharedPreferences
import org.json.JSONArray
import org.json.JSONObject

/**
 * A floating shortcut button drawn above the page.
 * [fx]/[fy] are 0..1 positions inside the free space of the screen, so the button stays on screen
 * when the phone rotates. [locked] buttons cannot be dragged (tap still works).
 */
data class FloatBtn(
    val id: Long,
    var action: String,      // back, forward, reload, home, tabs, menu, shot, full, bubbles, bookmark
    var label: String,
    var url: String,
    var color: Int,
    var icon: String,
    var fx: Float,
    var fy: Float,
    var size: Int,           // dp
    var alpha: Int,          // 20..100 %
    var locked: Boolean,
    var bmId: Long = 0       // bookmark this button follows; 0 = standalone link / older button
)

class FloatStore(private val prefs: SharedPreferences) {
    val items = mutableListOf<FloatBtn>()

    init {
        val s = prefs.getString("float_buttons", null)
        if (s != null) try {
            val arr = JSONArray(s)
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                items += FloatBtn(
                    o.getLong("id"), o.getString("a"), o.optString("l", ""), o.optString("u", ""),
                    o.optInt("c", 0xFF00B8E6.toInt()), o.optString("i", ""),
                    o.optDouble("x", 0.9).toFloat(), o.optDouble("y", 0.5).toFloat(),
                    o.optInt("s", 48), o.optInt("al", 90), o.optBoolean("k", false),
                    o.optLong("bm", 0)
                )
            }
        } catch (e: Exception) { items.clear() }
    }

    fun save() {
        val arr = JSONArray()
        items.forEach {
            arr.put(
                JSONObject().put("id", it.id).put("a", it.action).put("l", it.label).put("u", it.url)
                    .put("c", it.color).put("i", it.icon).put("x", it.fx.toDouble()).put("y", it.fy.toDouble())
                    .put("s", it.size).put("al", it.alpha).put("k", it.locked).put("bm", it.bmId)
            )
        }
        prefs.edit().putString("float_buttons", arr.toString()).apply()
    }
}

/** Copies a bookmark's link and look onto a floating button. True if anything changed. */
private fun FloatBtn.follow(b: Bookmark): Boolean {
    if (bmId == b.id && url == b.url && label == b.label && color == b.color && icon == b.icon) return false
    bmId = b.id; url = b.url; label = b.label; color = b.color; icon = b.icon
    return true
}

/**
 * A bookmark's link just changed from [oldUrl]: every floating button made
 * from it follows to the new link. Buttons saved before bookmark ids existed
 * are recognised by still pointing at [oldUrl] and become linked. A button
 * made from "Current page" is a standalone link and is left alone.
 */
fun syncFloatBtnToBookmark(floats: List<FloatBtn>, b: Bookmark, oldUrl: String): Boolean {
    var changed = false
    for (f in floats) {
        if (f.action != "bookmark") continue
        val linked = f.bmId != 0L && f.bmId == b.id
        val legacy = f.bmId == 0L && f.label != "Current page" && oldUrl.isNotEmpty() && f.url == oldUrl
        if (linked || legacy) changed = f.follow(b) || changed
    }
    return changed
}

/**
 * Reconciles floating buttons with the bookmarks as they are now (app start,
 * bookmark import). Linked buttons mirror their bookmark. Older unlinked
 * buttons are adopted when they match one bookmark by label+link, by link
 * alone, or — healing a button left behind by an earlier link replace — by a
 * label only one bookmark has.
 */
fun syncFloatBtnsWithBookmarks(floats: List<FloatBtn>, bookmarks: List<Bookmark>): Boolean {
    var changed = false
    for (f in floats) {
        if (f.action != "bookmark") continue
        val b = when {
            f.bmId != 0L -> bookmarks.firstOrNull { it.id == f.bmId }
            f.label == "Current page" -> null
            else -> bookmarks.filter { it.label == f.label && it.url == f.url }.singleOrNull()
                ?: bookmarks.filter { f.url.isNotEmpty() && it.url == f.url }.singleOrNull()
                ?: if (f.label.isNotEmpty()) bookmarks.filter { it.label == f.label }.singleOrNull() else null
        }
        if (b != null) changed = f.follow(b) || changed
    }
    return changed
}

/** A Notes / Drop tracker panel that is currently open (overlay or popup). */
class PanelHandle(val dismiss: () -> Unit)

/** Vertical layout that is as tall as its content but never taller than [maxH]. */
class CapLinear(ctx: android.content.Context) : android.widget.LinearLayout(ctx) {
    var maxH = Int.MAX_VALUE
    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val cap = android.view.View.MeasureSpec.makeMeasureSpec(
            minOf(android.view.View.MeasureSpec.getSize(heightSpec), maxH), android.view.View.MeasureSpec.AT_MOST
        )
        super.onMeasure(widthSpec, cap)
    }
}
