// ABOUTME: Resolves a tap against the displayed terminal cells and their hyperlink table.
// ABOUTME: Accepts web destinations only and leaves opening them to the confirmation dialog.
package ai.spaceport.mobile

import java.net.URI
import java.net.URISyntaxException
import uniffi.spaceport_mobile.MobileTerminal

private const val MAX_ADDRESS = 4096

private fun webAddress(text: String): String? {
    if (text.length !in 1..MAX_ADDRESS || text.any { it.code !in 33..126 }) return null
    val uri = try { URI(text) } catch (_: URISyntaxException) { return null }
    if (uri.scheme?.lowercase() !in listOf("https", "http") || uri.host.isNullOrEmpty() ||
        uri.rawUserInfo != null || uri.port !in -1..65535) return null
    return text
}

private val webLink = Regex("""\bhttps?://[^\s<>"']+""", RegexOption.IGNORE_CASE)

internal fun MobileTerminal.webLinkAt(column: Int, row: Int): String? {
    val columns = width.toInt()
    if (column !in 0 until columns || row !in 0 until height.toInt()) return null
    val index = row * columns + column
    val cell = cells.getOrNull(index) ?: return null
    if (cell.skip || cell.modifier.toInt() and 128 != 0) return null
    cell.hyperlink?.let { return hyperlinks.getOrNull(it.toInt())?.let(::webAddress) }

    // The grid has no wrap flag. Follow only a contiguous token across full rows.
    fun partOfToken(i: Int): Boolean {
        val glyph = cells[i]
        return !glyph.skip && glyph.hyperlink == null && glyph.modifier.toInt() and 128 == 0 &&
            glyph.symbol.isNotEmpty() && glyph.symbol.none(Char::isWhitespace)
    }
    if (!partOfToken(index)) return null
    var start = index
    while (start > 0 && partOfToken(start - 1)) {
        if (index - start >= MAX_ADDRESS) return null
        start--
    }
    // Track the text offset separately from the column. A glyph can take several UTF-16 units.
    var offset = 0
    val line = buildString {
        for (i in start until cells.size) {
            if (!partOfToken(i)) break
            if (i == index) offset = length
            if (cells[i].symbol.length > MAX_ADDRESS - length) return null
            append(cells[i].symbol)
        }
    }
    val match = webLink.findAll(line).firstOrNull { offset in it.range } ?: return null
    var text = match.value.trimEnd('.', ',', ';', ':', '!', '?')
    if (text.endsWith(')') && text.count { it == ')' } > text.count { it == '(' }) text = text.dropLast(1)
    if (offset >= match.range.first + text.length) return null
    return webAddress(text)
}
