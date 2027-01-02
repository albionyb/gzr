package com.gzbrowser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FloatBookmarkSyncTest {
    private fun bm(label: String, url: String, id: Long) =
        Bookmark(label, url, 0xFF112233.toInt(), id = id)

    private fun float(label: String, url: String, bmId: Long = 0, action: String = "bookmark") =
        FloatBtn(1, action, label, url, 0xFF445566.toInt(), "", 0f, 0f, 48, 90, false, bmId)

    @Test fun linkedFloatFollowsReplacedLink() {
        val b = bm("Raid", "https://example.com/new", 7)
        val f = float("Raid", "https://example.com/old", bmId = 7)
        assertTrue(syncFloatBtnToBookmark(listOf(f), b, "https://example.com/old"))
        assertEquals("https://example.com/new", f.url)
    }

    @Test fun legacyFloatMatchingOldLinkBecomesLinked() {
        val b = bm("Raid", "https://example.com/new", 7)
        val f = float("Raid", "https://example.com/old")
        assertTrue(syncFloatBtnToBookmark(listOf(f), b, "https://example.com/old"))
        assertEquals("https://example.com/new", f.url)
        assertEquals(7L, f.bmId)
    }

    @Test fun staleLegacyFloatHealsByUniqueLabel() {
        // Bookmark was already replaced once before ids existed: the button
        // still points at the older link, only the label matches.
        val b = bm("Raid", "https://example.com/new", 7)
        val f = float("Raid", "https://example.com/older")
        assertTrue(syncFloatBtnsWithBookmarks(listOf(f), listOf(b)))
        assertEquals("https://example.com/new", f.url)
        assertEquals(7L, f.bmId)
    }

    @Test fun duplicateLabelDoesNotGuess() {
        val a = bm("Raid", "https://example.com/a", 7)
        val b = bm("Raid", "https://example.com/b", 8)
        val f = float("Raid", "https://example.com/older")
        assertFalse(syncFloatBtnsWithBookmarks(listOf(f), listOf(a, b)))
        assertEquals("https://example.com/older", f.url)
        assertEquals(0L, f.bmId)
    }

    @Test fun currentPageFloatStaysStandalone() {
        val b = bm("Raid", "https://example.com/new", 7)
        val f = float("Current page", "https://example.com/old")
        assertFalse(syncFloatBtnToBookmark(listOf(f), b, "https://example.com/old"))
        assertFalse(syncFloatBtnsWithBookmarks(listOf(f), listOf(b)))
        assertEquals("https://example.com/old", f.url)
    }

    @Test fun otherActionsAndBookmarksAreUntouched() {
        val b = bm("Raid", "https://example.com/new", 7)
        val reload = float("", "", action = "reload")
        val other = float("Wiki", "https://example.com/wiki", bmId = 9)
        assertFalse(syncFloatBtnToBookmark(listOf(reload, other), b, "https://example.com/old"))
        assertEquals("https://example.com/wiki", other.url)
    }
}
