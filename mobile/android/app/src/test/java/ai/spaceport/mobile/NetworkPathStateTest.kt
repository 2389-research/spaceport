// ABOUTME: Exercises network path transition detection across activity recreations.
// ABOUTME: Skips initial registration callbacks on rotation while flagging real path changes.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NetworkPathStateTest {
    @Test fun skipsInitialCallbackAndSameNetworkOnRotation() {
        val state = NetworkPathState<String>()
        assertFalse(state.onAvailable("wifi-1"))
        assertEquals("wifi-1", state.last)
        // Recreating MainActivity re-registers and receives the same active network.
        assertFalse(state.onAvailable("wifi-1"))
        assertEquals("wifi-1", state.last)
    }

    @Test fun signalsChangeWhenNetworkSwitchesOrDrops() {
        val state = NetworkPathState<String>()
        assertFalse(state.onAvailable("wifi-1"))
        assertTrue(state.onAvailable("cell-2"))
        assertEquals("cell-2", state.last)
        assertTrue(state.onLost("cell-2"))
        assertTrue(state.onAvailable("wifi-3"))
        assertEquals("wifi-3", state.last)
    }
}
