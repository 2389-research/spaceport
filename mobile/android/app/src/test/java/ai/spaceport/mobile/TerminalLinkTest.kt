// ABOUTME: Checks web addresses against the cells the terminal paints.
// ABOUTME: Keeps hidden text and malformed hyperlink targets out of the browser.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.MobileCell
import uniffi.spaceport_mobile.MobileTerminal

class TerminalLinkTest {
    private fun grid(text: String, targets: List<String> = emptyList()): MobileTerminal {
        val cells = text.map { MobileCell(it.toString(), 0u, 0u, 0u, false) }
        return MobileTerminal(cells.size.toUShort(), 1u, cells, null, null, targets)
    }

    @Test fun tapUsesThePaintedColumnAndExcludesPunctuation() {
        val url = "https://example.org/a_(b)?q=x#top"
        val grid = grid("X ($url). http://localhost:3000/")
        grid.cells[0].symbol = "👋"
        grid.cells[1].skip = true
        assertEquals(url, grid.webLinkAt(3, 0))
        assertEquals(url, grid.webLinkAt(url.length + 2, 0))
        assertNull(grid.webLinkAt(url.length + 3, 0))
        assertNull(grid.webLinkAt(url.length + 4, 0))
        assertEquals("http://localhost:3000/", grid.webLinkAt(grid.cells.lastIndex, 0))
        assertNull(grid.webLinkAt(-1, 0))
        assertNull(grid.webLinkAt(3, 1))
    }

    @Test fun aPrintedAddressSpanningFullRowsOpensFromEitherRow() {
        val url = "https://example.org/path"
        val grid = grid(url).apply { width = 12u; height = 2u }
        assertEquals(url, grid.webLinkAt(0, 0))
        assertEquals(url, grid.webLinkAt(2, 1))
        assertNull(grid("https://example.org/" + "a".repeat(4096)).webLinkAt(0, 0))
    }

    @Test fun explicitTargetsWinEvenWhenTheLabelLooksLikeAUrl() {
        val url = "https://example.org/actual"
        val grid = grid("https://example.org/label", listOf(url, "file:///etc/hosts"))
        val cell = grid.cells.first()
        cell.hyperlink = 0u
        assertEquals(url, grid.webLinkAt(0, 0))
        cell.modifier = 128u
        assertNull(grid.webLinkAt(0, 0))
        cell.modifier = 0u
        cell.hyperlink = 1u
        assertNull(grid.webLinkAt(0, 0))
        cell.hyperlink = UInt.MAX_VALUE
        assertNull(grid.webLinkAt(0, 0))
    }

    @Test fun onlyUnambiguousWebAddressesReachConfirmation() {
        for (target in listOf("javascript:alert(1)", "file:///tmp/a", "https:///a", "https://me@example.org",
                              "https://example.org\n", "https://example.org/\u202E", "https://example.org:99999")) {
            val grid = grid("docs", listOf(target))
            grid.cells.first().hyperlink = 0u
            assertNull(target, grid.webLinkAt(0, 0))
        }
    }
}
