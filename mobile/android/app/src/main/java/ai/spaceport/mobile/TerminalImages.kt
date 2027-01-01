// ABOUTME: Keeps the pictures Herdr places in the terminal and decodes them off the UI thread.
// ABOUTME: Bounds untrusted image bytes by size, pixels and the memory all pictures share.
package ai.spaceport.mobile

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.RectF
import java.util.concurrent.Executor
import uniffi.spaceport_mobile.MobileImage
import uniffi.spaceport_mobile.MobileImageFormat
import uniffi.spaceport_mobile.MobileImagePlacement

/** Follows the drawn terminal's images. Call it on the UI thread; [worker] loads and decodes. */
internal class TerminalImages<Picture : Any>(
    private val worker: Executor,
    private val ui: Executor,
    private val decode: (MobileImage) -> Picture?,
    private val size: (Picture) -> Long,
    private val changed: () -> Unit,
) {
    private sealed interface Result<out Picture> {
        data class Ready<Picture>(val picture: Picture) : Result<Picture>
        data object Refused : Result<Nothing>
        /** The terminal moved on before the bytes were read. */
        data object Missing : Result<Nothing>
    }

    private var placements = emptyList<MobileImagePlacement>()
    private var load: ((ULong) -> MobileImage?)? = null
    private val pictures = HashMap<ULong, Picture>()
    /** Images that cannot be drawn. A resent image has a new serial. */
    private val refused = HashSet<ULong>()
    /** Sizes of images that did not fit in memory. Each gets another chance once it would fit. */
    private val waiting = HashMap<ULong, Long>()
    private var received = 0
    private var decoding = false

    operator fun get(serial: ULong): Picture? = pictures[serial]

    /** Serials are unique across sessions, so a picture outlives a change of [source]. */
    fun receive(next: List<MobileImagePlacement>, source: ((ULong) -> MobileImage?)?) {
        received++
        placements = next
        load = source
        val wanted = next.mapTo(HashSet()) { it.serial }
        pictures.keys.retainAll(wanted)
        refused.retainAll(wanted)
        waiting.keys.retainAll(wanted)
        waiting.values.removeAll(::fits)
        // Even an unchanged frame may now have bytes that an earlier load missed.
        decodeNext()
    }

    private fun fits(bytes: Long) = pictures.values.sumOf(size) + bytes <= MAX_PICTURE_BYTES

    private fun decodeNext() {
        val load = load
        if (decoding || load == null) return
        val next = placements.firstOrNull { it.serial !in pictures && it.serial !in refused && it.serial !in waiting } ?: return
        if (next.encodedBytes > MAX_ENCODED_BYTES) {
            refused += next.serial
            return decodeNext()
        }
        decoding = true
        val frame = received
        worker.execute {
            val result = read(next.serial, load)
            ui.execute {
                decoding = false
                finish(next.serial, result)
                // The session is between frames. The next one starts this again.
                if (result != Result.Missing || frame != received) decodeNext()
            }
        }
    }

    private fun read(serial: ULong, load: (ULong) -> MobileImage?): Result<Picture> = try {
        val image = load(serial)
        if (image == null) Result.Missing else decode(image)?.let { Result.Ready(it) } ?: Result.Refused
    } catch (_: IllegalStateException) {
        // The session closed while this waited for its turn.
        Result.Missing
    } catch (_: OutOfMemoryError) {
        Result.Refused
    }

    private fun finish(serial: ULong, result: Result<Picture>) {
        // The image may have scrolled away while it decoded.
        if (placements.none { it.serial == serial }) return
        when (result) {
            Result.Missing -> return
            Result.Refused -> refused += serial
            is Result.Ready -> {
                val bytes = size(result.picture)
                if (fits(bytes)) {
                    pictures[serial] = result.picture
                    changed()
                } else {
                    waiting[serial] = bytes
                }
            }
        }
    }

    companion object {
        /** Copied to the app's Java heap in one piece. A 4K screen of raw pixels needs 32 MiB. */
        val MAX_ENCODED_BYTES = 48uL * 1024u * 1024u
        /** Decoded bytes kept for one terminal. Images past this stay blank. */
        const val MAX_PICTURE_BYTES = 96L * 1024 * 1024
    }
}

/** Decodes remote image bytes. The result may be smaller than the original. */
internal object TerminalImageDecoder {
    /** Longest side kept. */
    const val MAX_SIDE = 3_200
    /** Kitty and Ghostty refuse longer sides. */
    private const val MAX_SOURCE_SIDE = 10_000
    private const val MAX_SOURCE_PIXELS = 32 * 1024 * 1024

    fun decode(image: MobileImage): Bitmap? {
        if (image.width !in 1u..MAX_SOURCE_SIDE.toUInt() || image.height !in 1u..MAX_SOURCE_SIDE.toUInt()) return null
        val width = image.width.toInt()
        val height = image.height.toInt()
        if (width * height > MAX_SOURCE_PIXELS) return null
        var step = 1
        while (maxOf(width, height) / step > MAX_SIDE) step *= 2
        return when (image.format) {
            MobileImageFormat.PNG -> png(image.data, width, height, step)
            MobileImageFormat.RGB -> raw(image.data, width, height, 3, step)
            MobileImageFormat.RGBA -> raw(image.data, width, height, 4, step)
        }
    }

    private fun png(data: ByteArray, width: Int, height: Int, step: Int): Bitmap? {
        val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(data, 0, data.size, options)
        // The header must agree with the size already checked, before any pixels are decoded.
        if (options.outMimeType != "image/png" || options.outWidth != width || options.outHeight != height) return null
        return BitmapFactory.decodeByteArray(data, 0, data.size, BitmapFactory.Options().apply {
            inSampleSize = step
            inScaled = false
        })
    }

    private fun raw(data: ByteArray, width: Int, height: Int, channels: Int, step: Int): Bitmap? {
        if (data.size != width * height * channels) return null
        // A line one pixel thick keeps that pixel.
        val columns = (width / step).coerceAtLeast(1)
        val rows = (height / step).coerceAtLeast(1)
        val bitmap = Bitmap.createBitmap(columns, rows, Bitmap.Config.ARGB_8888)
        val line = IntArray(columns)
        for (row in 0 until rows) {
            for (column in 0 until columns) {
                val at = (row * step * width + column * step) * channels
                fun channel(offset: Int) = data[at + offset].toInt() and 255
                line[column] = Color.argb(if (channels == 4) channel(3) else 255, channel(0), channel(1), channel(2))
            }
            bitmap.setPixels(line, 0, columns, 0, row, columns, 1)
        }
        return bitmap
    }
}

/** Where to draw: the part that shows, and the whole image placed so its crop fills that part. */
internal class ImageFrame(val visible: RectF, val whole: RectF)

internal fun MobileImagePlacement.frame(cellWidth: Float, cellHeight: Float): ImageFrame {
    val left = (x * cellWidth).toFloat()
    val top = (y * cellHeight).toFloat()
    val wholeWidth = (width * cellWidth / cropWidth).toFloat()
    val wholeHeight = (height * cellHeight / cropHeight).toFloat()
    val wholeLeft = left - (cropX * wholeWidth).toFloat()
    val wholeTop = top - (cropY * wholeHeight).toFloat()
    return ImageFrame(
        RectF(left, top, left + (width * cellWidth).toFloat(), top + (height * cellHeight).toFloat()),
        RectF(wholeLeft, wholeTop, wholeLeft + wholeWidth, wholeTop + wholeHeight),
    )
}
