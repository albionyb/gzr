package com.gzbrowser

import android.content.SharedPreferences
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/** A bubble. If [children] is non-null it is a folder (url unused). */
data class Bookmark(
    var label: String,
    var url: String,
    var color: Int,
    val children: MutableList<Bookmark>? = null,
    var icon: String = "",
    var profile: String = "",  // "" = open in the current tab's profile, "main" = Main, else a profile id
    // Stable identity, so a floating button made from this bookmark can follow
    // it when its link is replaced. 0 = not a stored bookmark (picker entry).
    val id: Long = newBookmarkId()
) {
    val isFolder: Boolean get() = children != null
}

fun newBookmarkId(): Long {
    var id = 0L
    while (id == 0L) id = UUID.randomUUID().mostSignificantBits
    return id
}

class BookmarkStore(private val prefs: SharedPreferences) {
    val items = mutableListOf<Bookmark>()
    private var assignedIds = false

    init {
        val s = prefs.getString("bookmarks", null)
        if (s != null) {
            items += parse(s) ?: emptyList()
            // Persist ids given to bookmarks saved before ids existed, so a
            // floating button linked to one still matches after a restart.
            if (assignedIds && items.isNotEmpty()) save()
        }
    }

    fun parse(s: String): List<Bookmark>? = try {
        // Bounded recursion: an import file must not be able to nest or
        // repeat its way into a stack overflow / OOM.
        assignedIds = false
        val budget = intArrayOf(1000)
        parseArray(JSONArray(s), 0, budget, HashSet())
    } catch (e: Exception) { null }

    private fun parseArray(arr: JSONArray, depth: Int, budget: IntArray, seen: MutableSet<Long>): List<Bookmark> {
        require(depth <= 4) { L10n.tr("bookmarks nested too deep") }
        return (0 until arr.length()).map {
            require(--budget[0] >= 0) { L10n.tr("too many bookmarks") }
            val o = arr.getJSONObject(it)
            val kids = if (o.has("children")) parseArray(o.getJSONArray("children"), depth + 1, budget, seen).toMutableList() else null
            var id = o.optLong("id", 0)
            if (id == 0L || !seen.add(id)) {
                id = newBookmarkId(); seen.add(id); assignedIds = true
            }
            Bookmark(
                o.getString("label").take(64), o.optString("url", "").take(4096),
                o.getInt("color"), kids, o.optString("icon", "").take(64), o.optString("p", "").take(64),
                id = id
            )
        }
    }

    fun toJson(): String = toArray(items).toString()

    private fun toArray(list: List<Bookmark>): JSONArray {
        val arr = JSONArray()
        list.forEach {
            val o = JSONObject().put("label", it.label).put("url", it.url).put("color", it.color)
            if (it.icon.isNotEmpty()) o.put("icon", it.icon)
            if (it.profile.isNotEmpty()) o.put("p", it.profile)
            if (it.id != 0L) o.put("id", it.id)
            if (it.children != null) o.put("children", toArray(it.children))
            arr.put(o)
        }
        return arr
    }

    /** The list (bubble row or a folder's children) that contains [b]. */
    fun parentList(b: Bookmark): MutableList<Bookmark>? {
        if (items.any { it === b }) return items
        for (f in items) {
            val c = f.children ?: continue
            if (c.any { it === b }) return c
        }
        return null
    }

    fun folders(): List<Bookmark> = items.filter { it.isFolder }

    /** Every non-folder bookmark, folder children included. */
    fun all(): List<Bookmark> {
        val out = mutableListOf<Bookmark>()
        fun walk(list: List<Bookmark>) {
            for (b in list) if (b.isFolder) walk(b.children.orEmpty()) else out += b
        }
        walk(items)
        return out
    }

    fun save() { prefs.edit().putString("bookmarks", toJson()).apply() }
}
