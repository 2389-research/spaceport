// ABOUTME: Checks which terminal pictures are loaded, kept, retried and refused.
// ABOUTME: Steps the worker and UI queues by hand so each race happens on purpose.
package ai.spaceport.mobile

import java.util.concurrent.Executor
import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.MobileImage
import uniffi.spaceport_mobile.MobileImageFormat
import uniffi.spaceport_mobile.MobileImagePlacement

class TerminalImagesTest {
    private class Queue : Executor {
        val tasks = ArrayDeque<Runnable>()
        override fun execute(task: Runnable) { tasks += task }
        fun step() = tasks.removeFirst().run()
    }

    private val worker = Queue()
    private val ui = Queue()
    private val loads = mutableListOf<ULong>()
    private val bytes = HashMap<ULong, Int>()
    private var redraws = 0
    /** A picture is its size in MiB; an empty image does not decode. */
    private val images = TerminalImages<Int>(worker, ui, { it.width.toInt().takeIf { mib -> mib > 0 } },
        { it * 1024L * 1024 }, { redraws++ })

    private fun load(serial: ULong): MobileImage? {
        loads += serial
        return bytes[serial]?.let { MobileImage(MobileImageFormat.PNG, it.toUInt(), 1u, ByteArray(0)) }
    }

    private fun placed(serial: ULong, encoded: ULong = 10u) =
        MobileImagePlacement(serial, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0, encoded)

    private fun show(vararg serials: Int) = images.receive(serials.map { placed(it.toULong()) }, ::load)

    private fun settle() {
        while (worker.tasks.isNotEmpty() || ui.tasks.isNotEmpty()) {
            if (worker.tasks.isNotEmpty()) worker.step()
            if (ui.tasks.isNotEmpty()) ui.step()
        }
    }

    @Test fun aPictureLoadsOnceAndLeavesWithItsPlacement() {
        bytes[1u] = 1
        show(1, 1)
        assertNull(images[1u])
        settle()
        assertEquals(1, images[1u])
        show(1)
        settle()
        assertEquals(listOf<ULong>(1u), loads)
        assertEquals(1, redraws)
        show()
        assertNull(images[1u])
    }

    @Test fun aPictureThatLeftWhileDecodingIsNotKept() {
        bytes[1u] = 1
        show(1)
        worker.step()
        show()
        settle()
        assertNull(images[1u])
        assertEquals(0, redraws)
    }

    @Test fun missedBytesWaitForTheNextFrame() {
        show(1)
        settle()
        assertEquals("no spinning between frames", 1, loads.size)
        bytes[1u] = 1
        show(1)
        settle()
        assertEquals(1, images[1u])
        // A frame that arrives during a missed load starts another.
        bytes.clear()
        show(2)
        worker.step()
        bytes[2u] = 1
        show(2)
        settle()
        assertEquals(1, images[2u])
    }

    @Test fun aClosedSessionIsAMissNotARefusal() {
        images.receive(listOf(placed(1u))) { throw IllegalStateException("MobileSession object has already been destroyed") }
        settle()
        bytes[1u] = 1
        show(1)
        settle()
        assertEquals(1, images[1u])
        images.receive(listOf(placed(2u)), null)
        assertTrue(worker.tasks.isEmpty())
        assertNull(images[2u])
    }

    @Test fun aBadImageIsTriedOnceAndDoesNotBlockTheNext() {
        bytes[1u] = 0
        bytes[2u] = 1
        show(1, 2)
        settle()
        show(1, 2)
        settle()
        assertNull(images[1u])
        assertEquals(1, images[2u])
        assertEquals(listOf<ULong>(1u, 2u), loads)
    }

    @Test fun anImageTooLargeToCopyIsNeverLoaded() {
        bytes[1u] = 1
        bytes[2u] = 1
        val limit = TerminalImages.MAX_ENCODED_BYTES
        images.receive(listOf(placed(1u, limit + 1u), placed(2u, limit)), ::load)
        settle()
        assertEquals(listOf<ULong>(2u), loads)
        assertNull(images[1u])
        assertEquals(1, images[2u])
    }

    @Test fun runningOutOfMemoryRefusesTheImage() {
        images.receive(listOf(placed(1u))) { loads += it; throw OutOfMemoryError() }
        settle()
        show(1)
        settle()
        assertEquals(listOf<ULong>(1u), loads)
    }

    @Test fun picturesOverBudgetWaitForRoom() {
        bytes[1u] = 60
        bytes[2u] = 60
        bytes[3u] = 36
        show(1, 2, 3)
        settle()
        assertEquals(listOf(60, null, 36), listOf(images[1u], images[2u], images[3u]))
        show(1, 2, 3)
        settle()
        assertEquals("a full store does not decode again", 3, loads.size)
        show(2, 3)
        settle()
        assertEquals(listOf(60, 36), listOf(images[2u], images[3u]))
    }

    @Test fun aSmallPictureLeavingDoesNotDecodeALargeOneAgain() {
        bytes[1u] = 60
        bytes[2u] = 60
        for (small in 3..6) bytes[small.toULong()] = 1
        for (small in 3..6) {
            show(1, 2, small)
            settle()
            assertEquals(1, images[small.toULong()])
        }
        assertEquals(listOf<ULong>(1u, 2u, 3u, 4u, 5u, 6u), loads)
    }
}
