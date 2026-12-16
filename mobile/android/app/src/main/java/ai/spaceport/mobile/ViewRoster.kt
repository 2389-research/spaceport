// ABOUTME: Selects one agent reading of a projection by a typed key, for a read-only roster.
// ABOUTME: Resolves against its projection, refusing duplicates, retargets, absent keys and other connections.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileView

/**
 * What one reading is selected by: the saved connection, the daemon boot and the pane, as three
 * parts rather than as one text.
 *
 * A pane id names a session only inside one daemon boot of one saved connection, so all three
 * parts are kept and nothing else is. A status, revision, sequence, title or display name changes
 * without making a selection stale, so none of them may enter the key.
 *
 * Comparing the parts separately is what keeps two sessions apart: glued into one text, a part
 * that holds the separator reads as the next part, and two different sessions share a key. Two
 * keys are equal only when all three parts are, and no part is ever parsed back out.
 *
 * Build one with [rosterKey], which refuses a reading that names no session.
 */
internal data class RosterKey(val host: String, val bootId: String, val paneId: String) {
    /**
     * The host key is opaque and nothing displays, parses or decodes it, so neither does this
     * text: a log line or a failure message cannot print the connection, the boot or the pane.
     */
    override fun toString(): String = "RosterKey(redacted)"
}

/**
 * A roster selection recorded in one connection generation: which agent session, and the
 * connection that read it.
 *
 * It carries no reading, status or time of its own. Those come from the projection the
 * selection is resolved against, so a screen never shows a status that outlived the snapshot
 * that reported it.
 */
internal data class RosterSelection(val key: RosterKey, val generation: Long) {
    /** Nothing displays or logs the key, so neither does this text. */
    override fun toString(): String = "RosterSelection(generation=$generation, key=redacted)"
}

/**
 * What one projection answers for a selection: the reading it names, or why it names none.
 *
 * The reasons stay apart so a caller that routes the same selection tells a reconnect from a
 * repeated listing and from a session this projection published nothing about. None of them
 * reports a status, a title or an agent name, so no answer here can be read as a state of the
 * session.
 */
internal sealed interface RosterResolution {
    /** The projection's own reading of the session [RosterSelection.key] names. */
    data class Named(val reading: MobileAgentObservation) : RosterResolution

    /** The selection was recorded in another connection generation. */
    data object OtherGeneration : RosterResolution

    /** The projection names this key more than once, so no rule may prefer one of its readings. */
    data object Ambiguous : RosterResolution

    /** The projection names this key no times. */
    data object Absent : RosterResolution
}

/**
 * The agent readings one projection published, ready to be selected and resolved.
 *
 * This is `MobileView.observations` and nothing else: it copies no reading, holds only that list
 * of the projection's own records, and neither activates a pane nor authorizes input. A screen
 * selects a session by the key of its reading, and resolves that selection only against a roster
 * built from the projection the screen is showing.
 *
 * [generation] is the caller's own count of how many times the connection behind that projection
 * has started. It is compared and never derived here, so a caller keeps one counter that only
 * increases for a saved connection and starts a new one when it reconnects.
 */
internal class ViewRoster(view: MobileView, private val generation: Long) {
    /**
     * The readings the projection listed, in its order and nothing else.
     *
     * The records are the projection's own and not copies, so a lookup asks every one of them
     * which key it names now: a reading written in place after this roster was built is still
     * seen. The list is copied, so a reading the projection appends or drops afterwards cannot
     * join a roster built without it.
     */
    private val observations: List<MobileAgentObservation> = view.observations.toList()

    /**
     * The readings this projection names exactly once, by the key their parts made here.
     *
     * The three parts and the reading are taken together, once, so the index is never extended
     * from a record that may have changed since: the reading kept is the projection's own, and
     * its status, reading and coverage are the ones this snapshot published.
     *
     * A key two readings share names neither: the daemon listed one session twice, so no rule
     * here may prefer the first listing or the later one, and the key selects nothing. A reading
     * that names no session is not in this map at all.
     */
    private val readings: Map<RosterKey, MobileAgentObservation> =
        observations
            .mapNotNull { observation -> rosterKey(observation)?.let { key -> key to observation } }
            .groupBy({ (key, _) -> key }, { (_, observation) -> observation })
            .mapNotNull { (key, named) -> named.singleOrNull()?.let { key to it } }
            .toMap()

    /**
     * Records [key] as the selection, or null when this projection names no single reading for
     * it.
     *
     * An unknown key and a key this projection names twice both select nothing, so a screen keeps
     * no selection the projection it is showing cannot answer.
     */
    fun select(key: RosterKey): RosterSelection? =
        reading(key)?.let { RosterSelection(key, generation) }

    /**
     * The reading [selection] names in this projection, or null.
     *
     * A selection recorded in another connection generation resolves to nothing: a pane id names
     * one session only inside one daemon boot of one connection, so a reconnect reads a session
     * this key cannot vouch for. The reading returned is the projection's own record, so its
     * status, reading and coverage are the ones this snapshot published.
     *
     * [resolution] states the same answer with the reason kept, so a caller showing a reading and
     * a caller routing one ask a single question here.
     */
    fun resolve(selection: RosterSelection): MobileAgentObservation? =
        (resolution(selection) as? RosterResolution.Named)?.reading

    /**
     * What this projection answers for [selection], with the reason it answers nothing kept.
     *
     * A key this roster recorded twice keeps answering [RosterResolution.Ambiguous] even when the
     * projection names it once now, because the reading kept under it is not the reading the key
     * names: a rewritten record and a re-listing are not a difference this roster may rank.
     */
    fun resolution(selection: RosterSelection): RosterResolution {
        if (selection.generation != generation) return RosterResolution.OtherGeneration
        return when (listings(selection.key)) {
            0 -> RosterResolution.Absent
            1 -> reading(selection.key)?.let(RosterResolution::Named) ?: RosterResolution.Ambiguous
            else -> RosterResolution.Ambiguous
        }
    }

    /**
     * The projection's reading for [key], or null when it names none of this projection's.
     *
     * A UniFFI record can be written after it is published, so the reading this roster kept is
     * answered only while it still names [key] and still names it alone: a record retargeted to
     * another pane in place is no longer the session the key names, and a record retargeted onto
     * [key] makes the key name two readings, which selects neither. A screen shows no reading
     * under that key.
     */
    private fun reading(key: RosterKey): MobileAgentObservation? =
        readings[key]?.takeIf { kept -> rosterKey(kept) == key && namedOnce(key) }

    /**
     * Whether exactly one of the listed readings names [key] now.
     *
     * Each of these readings was listed once under its own key when this roster was built, so a
     * second one naming [key] was written in place afterwards. The key then names no single
     * session, and no rule here may prefer the reading recorded under it or the one that moved
     * onto it.
     */
    private fun namedOnce(key: RosterKey): Boolean = listings(key) == 1

    /** How many of the listed readings name [key] now. */
    private fun listings(key: RosterKey): Int =
        observations.count { observation -> rosterKey(observation) == key }
}

/**
 * The key one reading is selected by, or null when the reading names no session.
 *
 * The three parts are the projection's own, each copied as a string that cannot change under this
 * roster. Every part must be present: a projection that names no connection, no daemon boot or no
 * pane names no session, so it is refused here rather than selected under a guessed id.
 */
internal fun rosterKey(observation: MobileAgentObservation): RosterKey? {
    val host = observation.host
    val bootId = observation.bootId
    val paneId = observation.paneId
    return if (host.isEmpty() || bootId.isEmpty() || paneId.isEmpty()) null else RosterKey(host, bootId, paneId)
}
