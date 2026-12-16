// ABOUTME: Keeps the unsent composer content in its retained SSH session.
// ABOUTME: Requires an explicit destination choice after the original input target changes.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.InputTarget

/**
 * Names the one draft a confirmation belongs to.
 *
 * Two sessions may compose identical text for the same pane, and their drafts are still different
 * drafts. The policy compares this token by reference, so a confirmation can never be reused by
 * another session. It never leaves memory and carries no content or durable identifier.
 */
internal class DraftOwner

internal class SessionDraft {
    /** This draft's in-memory identity for [DraftLossPolicy.permits]. */
    val owner = DraftOwner()
    var note = ""
    var file: DraftFile? = null
    var png: ByteArray? = null
    var destination: InputTarget? = null
        private set
    var label = ""
        private set

    /** True until text, a screenshot or a file is waiting to be sent. */
    val isEmpty get() = note.isEmpty() && png == null && file == null

    fun present(target: InputTarget, name: String) {
        if (isEmpty || destination == target) retarget(target, name)
    }

    fun retarget(target: InputTarget, name: String) {
        destination = target
        label = name
    }

    fun canSend(target: InputTarget?) = target != null && target == destination

    fun clear() {
        note = ""
        png = null
        file = null
        destination = null
        label = ""
    }
}
