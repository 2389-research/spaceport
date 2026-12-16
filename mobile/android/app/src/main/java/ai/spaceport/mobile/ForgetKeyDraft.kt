// ABOUTME: Preflights the drafts forgetting a trusted host key would discard on its endpoint.
// ABOUTME: Binds the reviewed fingerprint and the exact endpoint batch, so a stale answer forgets nothing.
package ai.spaceport.mobile

/**
 * The trusted-key forget a person must approve before it discards an unsent draft.
 *
 * A trusted key covers every account on one host and port. `HostDetailScreen.forget` clears the pin
 * for the endpoint and `Pages.closeEndpoint` then ends every retained session that trusted it,
 * including sibling accounts' sessions, and the connection screen's failed attempt ends the other
 * sessions on that endpoint before it verifies again. `SessionController.close` clears the only copy
 * of a session's draft, so those sessions leave together or not at all: one approval names the whole
 * batch and every draft it would discard.
 *
 * The answer also names the fingerprint the person reviewed. A pin cleared or saved for a different
 * key since the question is a different forget, so [permits] refuses it and no caller clears a key
 * the person did not see. The batch must still be the same sessions, and every approved draft must
 * still be the draft the person saw.
 *
 * This policy is nonvisual and read-only: it clears no pin, closes no session and writes no draft. A
 * later caller still performs the forget after [permits] agrees. What one session's leave discards
 * stays with [RetainedForget], which [preflight] and [permits] delegate to.
 */
internal object ForgetKeyDraft {
    /** The fingerprint and every draft one person approved for a trusted-key forget. */
    class Approval(
        /** The saved fingerprint the person reviewed; another pin is a different forget. */
        val pin: String,
        /** Every session the forget ends, and every draft it would discard. */
        val forget: RetainedForget.Approval,
    )

    /**
     * Every saved session on one host and port, in the order the catalog lists them.
     *
     * A trusted key covers one host and port, so forgetting it ends each account's retained session
     * there, sibling accounts included; a session saved for another port is not in the batch.
     */
    fun endpointBatch(endpoint: String, profiles: List<HostProfile>): List<HostProfile> =
        profiles.filter { it.endpoint == endpoint }

    /**
     * Every retained session on [host]'s endpoint except [host], for an attempt that verifies again.
     *
     * A failed attempt clears the pin for the whole endpoint and ends every other retained session on
     * it, sibling accounts included, then reconnects [host]: that session keeps its draft, so it is
     * the one session the question does not name.
     */
    fun siblingBatch(host: HostProfile, retained: Collection<HostProfile>): List<HostProfile> =
        retained.filter { it != host && it.endpoint == host.endpoint }

    /**
     * The approval forgetting [pin] for [targets] needs, or null when that forget discards no draft.
     *
     * [targets] holds every retained session the forget ends: the whole endpoint from Host Details,
     * or the siblings a failed attempt no longer trusts before it verifies again. [draftOf] reads a
     * retained session's only draft store and answers null for a session this phone does not retain.
     * Asking clears no pin and closes nothing.
     */
    fun preflight(
        pin: String,
        targets: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        val forget = RetainedForget.preflight(RetainedLeave.Action.Forget, targets, draftOf)
            ?: return null
        return Approval(pin, forget)
    }

    /**
     * True only while forgetting [approval]'s key would still discard exactly the approved drafts.
     *
     * [savedPin] is the fingerprint this phone stores for the endpoint now. A cleared pin, or one
     * saved for a different key, is not the key the person reviewed, so the whole forget refuses.
     * The batch must still be the same sessions and every approved draft the one the person saw;
     * [RetainedForget.permits] decides both. A gained, edited, retargeted, recreated, sent or closed
     * draft refuses, so the caller asks again and that answer names whatever the forget would discard
     * now.
     */
    fun permits(
        approval: Approval,
        savedPin: String?,
        targets: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.pin != savedPin) return false
        return RetainedForget.permits(approval.forget, RetainedLeave.Action.Forget, targets, draftOf)
    }
}
