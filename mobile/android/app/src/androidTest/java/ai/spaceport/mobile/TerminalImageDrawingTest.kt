// ABOUTME: Decodes real image bytes and draws them through the terminal view on a device.
// ABOUTME: Checks size limits, cropping, and which images sit behind or in front of text.
package ai.spaceport.mobile

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.view.View.MeasureSpec
import androidx.test.platform.app.InstrumentationRegistry
import java.io.ByteArrayOutputStream
import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.MobileCell
import uniffi.spaceport_mobile.MobileImage
import uniffi.spaceport_mobile.MobileImageFormat
import uniffi.spaceport_mobile.MobileImagePlacement
import uniffi.spaceport_mobile.MobileTerminal

class TerminalImageDrawingTest {
    private val blue = 0xff0066bb.toInt()
    private val orange = 0xffd75513.toInt()

    private fun encoded(width: Int, height: Int, format: Bitmap.CompressFormat = Bitmap.CompressFormat.PNG): ByteArray {
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        bitmap.eraseColor(blue)
        return ByteArrayOutputStream().also { bitmap.compress(format, 100, it) }.toByteArray()
    }

    private fun image(format: MobileImageFormat, width: Int, height: Int, data: ByteArray) =
        MobileImage(format, width.toUInt(), height.toUInt(), data)

    @Test fun decodesEachFormatWithItsColors() {
        val png = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.PNG, 3, 2, encoded(3, 2))))
        assertEquals(listOf(3, 2, blue), listOf(png.width, png.height, png.getPixel(2, 1)))
        val rgb = byteArrayOf(0, 0x66, 0xbb.toByte(), 0xd7.toByte(), 0x55, 0x13)
        val raw = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.RGB, 2, 1, rgb)))
        assertEquals(listOf(blue, orange), listOf(raw.getPixel(0, 0), raw.getPixel(1, 0)))
        val rgba = byteArrayOf(0, 0x66, 0xbb.toByte(), -1, 9, 9, 9, 0)
        val clear = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.RGBA, 2, 1, rgba)))
        assertEquals(listOf(blue, 0), listOf(clear.getPixel(0, 0), Color.alpha(clear.getPixel(1, 0))))
    }

    @Test fun refusesBytesThatDisagreeWithTheirDescription() {
        val png = encoded(3, 2)
        for (bad in listOf(
            image(MobileImageFormat.PNG, 4, 2, png),
            image(MobileImageFormat.PNG, 3, 2, png.copyOf(20)),
            image(MobileImageFormat.PNG, 3, 2, "not an image".toByteArray()),
            image(MobileImageFormat.PNG, 3, 2, encoded(3, 2, Bitmap.CompressFormat.JPEG)),
            image(MobileImageFormat.RGB, 2, 1, ByteArray(5)),
            image(MobileImageFormat.RGBA, 0, 1, ByteArray(0)),
            image(MobileImageFormat.RGB, 10_001, 1, ByteArray(30_003)),
            image(MobileImageFormat.PNG, 10_000, 10_000, png),
        )) assertNull("${bad.format} ${bad.width}x${bad.height}", TerminalImageDecoder.decode(bad))
    }

    @Test fun shrinksAnImageWiderThanAnyScreen() {
        val side = TerminalImageDecoder.MAX_SIDE + 1
        val png = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.PNG, side, 4, encoded(side, 4))))
        assertTrue("${png.width}", png.width in side / 2 - 1..side / 2 + 1)
        val raw = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.RGB, side, 4, ByteArray(side * 12) { 0x40 })))
        assertEquals(listOf(side / 2, 2, 0xff404040.toInt()), listOf(raw.width, raw.height, raw.getPixel(raw.width - 1, 1)))
        val line = requireNotNull(TerminalImageDecoder.decode(image(MobileImageFormat.RGB, side, 1, ByteArray(side * 3) { 0x40 })))
        assertEquals(listOf(side / 2, 1), listOf(line.width, line.height))
    }

    /** Draws a grid of solid blocks and spaces, and reads the color at the middle of a cell. */
    private fun draw(rows: List<String>, images: List<MobileImagePlacement>, pictures: Map<ULong, Bitmap>, background: UInt = 0u): (Int, Int) -> Int {
        lateinit var drawn: Bitmap
        var cellWidth = 0
        var cellHeight = 0
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            val context = InstrumentationRegistry.getInstrumentation().targetContext
            val view = TerminalSurface(context, { _, _ -> false }, {}, {}, {}, {}, 13) { pictures[it] }
            view.measure(MeasureSpec.makeMeasureSpec(600, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(600, MeasureSpec.EXACTLY))
            view.layout(0, 0, 600, 600)
            cellWidth = view.gridSize.cellWidth
            cellHeight = view.gridSize.cellHeight
            val cells = rows.joinToString("").map { MobileCell(it.toString(), 0u, background, 0u, false) }
            view.update(MobileTerminal(rows[0].length.toUShort(), rows.size.toUShort(), cells, null, null, images = images), null)
            drawn = Bitmap.createBitmap(600, 600, Bitmap.Config.ARGB_8888)
            view.draw(Canvas(drawn))
        }
        return { column, row -> drawn.getPixel(column * cellWidth + cellWidth / 2, row * cellHeight + cellHeight / 2) }
    }

    private fun placed(serial: Int, x: Double, y: Double, width: Double, height: Double, z: Int = 0,
        cropX: Double = 0.0, cropWidth: Double = 1.0) =
        MobileImagePlacement(serial.toULong(), x, y, width, height, cropX, 0.0, cropWidth, 1.0, z)

    private val twoColors = Bitmap.createBitmap(intArrayOf(blue, orange), 2, 1, Bitmap.Config.ARGB_8888)
        .let { Bitmap.createScaledBitmap(it, 200, 100, false) }
    private val empty = terminalColor(0u, false)

    @Test fun anImageFillsExactlyItsCells() {
        val at = draw(List(4) { "      " }, listOf(placed(1, 1.0, 1.0, 4.0, 2.0)), mapOf<ULong, Bitmap>(1uL to twoColors))
        assertEquals(listOf(empty, blue, blue, orange, orange, empty), (0..5).map { at(it, 1) })
        assertEquals(listOf(empty, blue, blue, empty), (0..3).map { at(1, it) })
    }

    @Test fun aCropStretchesOverItsCellsAndStopsAtTheGrid() {
        val right = placed(1, 1.0, 0.0, 2.0, 1.0, cropX = 0.5, cropWidth = 0.5)
        val at = draw(listOf("    "), listOf(right), mapOf<ULong, Bitmap>(1uL to twoColors))
        assertEquals(listOf(empty, orange, orange, empty), (0..3).map { at(it, 0) })
        val wide = draw(listOf("  "), listOf(placed(1, 0.0, 0.0, 8.0, 2.0)), mapOf<ULong, Bitmap>(1uL to twoColors))
        assertEquals(listOf(blue, blue, empty), (0..2).map { wide(it, 0) })
        assertEquals(empty, wide(0, 1))
    }

    @Test fun layersFollowTheirOrderAroundText() {
        val ink = terminalColor(0u, true)
        fun solid(color: Int) = Bitmap.createBitmap(4, 4, Bitmap.Config.ARGB_8888).apply { eraseColor(color) }
        val pictures = mapOf<ULong, Bitmap>(1uL to solid(blue), 2uL to solid(orange))
        // The view paints every cell's own background first, so an image behind text still covers it.
        val behind = draw(listOf("\u2588  "), listOf(placed(1, 0.0, 0.0, 2.0, 1.0, z = -1)), pictures, background = 2u)
        assertEquals(listOf(ink, blue), (0..1).map { behind(it, 0) })
        assertNotEquals(empty, behind(2, 0))
        val front = draw(listOf("\u2588 "), listOf(placed(1, 0.0, 0.0, 2.0, 1.0), placed(2, 1.0, 0.0, 1.0, 1.0, z = 1)), pictures)
        assertEquals(listOf(blue, orange), (0..1).map { front(it, 0) })
    }

    @Test fun aPictureThatIsNotReadyLeavesTheTextAlone() {
        val at = draw(listOf("\u2588 "), listOf(placed(1, 0.0, 0.0, 2.0, 1.0)), emptyMap())
        assertEquals(listOf(terminalColor(0u, true), empty), (0..1).map { at(it, 0) })
    }
}
