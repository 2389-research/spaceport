// ABOUTME: Owns one Briefing roster row's detail and the separate terminal visit it may open.
// ABOUTME: Reads a row without its terminal, revalidates its pane before entry, and returns the caller's place.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.InputTarget
import uniffi.spaceport_mobile.MobileView

/**
 * What a tap on one prepared roster row left in hand.
 *
 * The cases stay apart because each is a different thing to tell the person and a different next
 * step: a row this projection names, a row it names not at all, and a tap that arrived while a
 * terminal visit was already open.
 */
internal sealed interface BriefingChoice {
    /**
     * The projection names the tapped row exactly once, so the row is the person's to read.
     *
     * Reading the row and entering its terminal are two steps, not one. [selection] is the row the
     * roster marks and the detail shows, taken from the projection's own reading of that session;
     * [route] is whether its pane is one this projection places, or why it gives none. A
     * [BriefingRoute.Ready] route is the answer Terminal asks about again through
     * [BriefingVisit.openTerminal]; a tap here enters nothing by itself. An offline or unplaced row
     * still comes back [Named] with a refused route: a retained report still names its session, its
     * place and the time it was read, so the row keeps its detail while only the terminal is
     * withheld.
     */
    data class Named(
        /** The row this tap bound, by the key the row carried and the generation that drew it. */
        val selection: RosterSelection,
        /** The row's route to its pane now, which is what permission to enter Terminal rests on. */
        val route: BriefingRoute,
    ) : BriefingChoice

    /**
     * The projection names no row for this tap, for [reason], so the selection in hand stands.
     *
     * A [reason] that names no session of this projection is a row from another generation,
     * connection or daemon boot, a session listed twice, or a session it published nothing about.
     */
    data class Refused(val reason: BriefingRefusal) : BriefingChoice

    /**
     * A terminal visit was already in hand, so this tap changed nothing.
     *
     * No roster is drawn while a visit is in hand, so a tap that arrives now was delivered twice or
     * was queued before the visit began. A row named this late is not a substitute for the one the
     * person chose: the open visit keeps its own row, destination, anchor and place.
     */
    data object AlreadyVisiting : BriefingChoice
}

/**
 * What an explicit Terminal request left in hand.
 *
 * The cases stay apart because a person is told something different by each: the visit that opened
 * and where it goes, a row that gives no terminal and why, a request that arrived before any row
 * was chosen, and a second request while a visit was already in hand.
 */
internal sealed interface BriefingTerminal {
    /** The row's pane is one this projection places, so the visit is in hand and [route] is where it goes. */
    data class Opened(
        /** The destination the caller navigates to now, and the anchor its return comes from. */
        val route: BriefingRoute.Ready,
    ) : BriefingTerminal

    /**
     * The selected row gives no terminal now, for [reason], so no visit began and no way back is held.
     *
     * The row stays the person's to read: a refusal withholds the terminal only.
     */
    data class Refused(val reason: BriefingRefusal) : BriefingTerminal

    /** No row was chosen, so there is no row whose terminal could open. */
    data object NothingChosen : BriefingTerminal

    /**
     * A visit was already in hand, so this request changed nothing.
     *
     * Terminal is one target on one detail, so a second request was delivered twice or was queued
     * behind the first: the open visit keeps its own row, destination, anchor and place.
     */
    data object AlreadyVisiting : BriefingTerminal
}

/**
 * What a return from a terminal visit leaves in hand: the row the person left, where it routes now,
 * the caller's own place in what it was reading, whether the detail was open and the unsent draft's
 * destination.
 *
 * [route] is answered against the projection the caller holds at the return, so a pane that ended,
 * was replaced, is listed twice or belongs to another boot or connection comes back refused and the
 * terminal stays shut. [position] is the caller's own place, handed in when it asked for Terminal
 * and kept verbatim: it is never recomputed from [route], so a reading that reordered or retitled
 * its sessions returns the person to where they were reading and not to wherever the row now
 * stands. [detail] records that the person left from the row's detail, and [draft] names only the
 * destination their unsent text belonged to, never its text or permission to send it, so a changed
 * generation cannot inherit a sendable draft.
 */
internal data class BriefingReturn(
    /** The row the person left, by the key it carried and the generation it was chosen in. */
    val selection: RosterSelection,
    /** The row's route to its pane now, or why this projection gives none. */
    val route: BriefingRoute,
    /** The caller's own place in what it was reading, unchanged from the Terminal request. */
    val position: Int,
    /** Whether the person left from the row's detail, so the return opens that detail again. */
    val detail: Boolean = false,
    /** The unsent draft's destination when the person left, or null when none was kept. */
    val draft: InputTarget? = null,
) {
    /** No identifier, name or draft target is printed by a log line or failure message. */
    override fun toString(): String =
        "BriefingReturn(selection=$selection, route=$route, position=$position, detail=$detail, " +
            "draft=${if (draft == null) "none" else "redacted"})"
}

/**
 * One Briefing roster row, its detail, and the separate terminal visit the person may open.
 *
 * The owner copies neither a projection nor a reading. It holds the row the person chose, as a
 * [RosterSelection], and, only while a terminal visit is in hand, the [BriefingAnchor] that brings
 * them back to it and the caller's own place in what it was reading. The projection and its
 * generation are supplied to every question instead of being kept, so a projection this owner was
 * never shown cannot become a destination, and a reconnect is answered by the projection the caller
 * holds now.
 *
 * Reading a row and entering its terminal are two steps, and a tap is only the first: [select]
 * binds the row the roster marks and the detail shows, and opens nothing. [openTerminal] is the
 * explicit Terminal action: it asks [BriefingRoute.validate] for the row's route again against the
 * projection in hand, and keeps the way back only once that answer is ready. [back] ends the visit
 * and answers both what the row routes to now and the place the caller handed in.
 *
 * This owner is non-activated. It reads no clock, transport, terminal, store or file, and it
 * focuses, resizes, attaches to, spawns, connects, sends and marks nothing reviewed. A caller still
 * navigates through the existing path it already owns, and the terminal that path shows stays the
 * ordinary interactive one with its own input target. One instance belongs to one screen and is
 * driven from the UI thread; it holds no lock and no worker.
 */
internal class BriefingVisit {
    /** The row the roster marks, which outlives the visit it opened. */
    private var chosen: RosterSelection? = null

    /** The terminal visit in hand: the row it opened for, where the caller was reading and what it left. */
    private data class InHand(
        val anchor: BriefingAnchor,
        val position: Int,
        val detail: Boolean,
        val draft: InputTarget?,
    )

    /** The visit in hand, or null when the person is on the roster or on a row's detail. */
    private var visiting: InHand? = null

    /**
     * The row the roster is to mark in its next drawing, or null while the person has chosen none.
     *
     * The row outlives the visit, so a return marks the same session again at whatever place the
     * next reading lists it in. A row bound in another generation names no row of [generation] and
     * is not offered: a pane id names one session only inside one connection generation, so the
     * caller asks for a fresh choice rather than marking a leftover.
     */
    fun selection(generation: Long): RosterSelection? = chosen?.takeIf { it.generation == generation }

    /**
     * What [key], tapped on a roster drawn in [drawnIn], leaves in hand for [view].
     *
     * The tap carries the row's own [RosterKey] and nothing else, so no label, status, title, row
     * number or focused pane names the row. [drawnIn] is the generation of the drawing that row was
     * tapped on, and the key is bound to it once: a tap from a drawing this projection has already
     * left names no session and is refused, rather than resolving to whatever now holds its pane.
     * The roster hands a row's key and nothing else, so the caller supplies the generation it drew
     * that roster with, not the one a later projection arrived in.
     *
     * The two questions are asked separately. [ViewRoster] answers whether [view] names this key
     * exactly once now, which is what makes the row the person's to read; [BriefingRoute.validate]
     * answers whether its pane is one this projection places, which is what Terminal will need. The
     * first refuses a row whose session was removed, retargeted or listed twice, so it never becomes
     * a selection at all; the second keeps an ended connection, another boot or an unplaced pane
     * from offering one. Neither opens a terminal: a ready route only says that [openTerminal] may
     * ask again, and an offline row is read while its terminal stays withheld.
     */
    fun select(view: MobileView, generation: Long, key: RosterKey, drawnIn: Long): BriefingChoice {
        // A visit in hand is not this tap's to reshape: no roster is drawn behind it, so this is a
        // repeated or queued callback, and the row it opened for stays the person's.
        if (visiting != null) return BriefingChoice.AlreadyVisiting
        val bound = RosterSelection(key, drawnIn)
        return when (val route = BriefingRoute.validate(view, generation, bound)) {
            // A ready route names a session this projection places, so the row is the person's to
            // read. Entering its terminal is the separate request [openTerminal] answers.
            is BriefingRoute.Ready -> {
                chosen = route.anchor.selection
                BriefingChoice.Named(route.anchor.selection, route)
            }

            // A refused route withholds the terminal and nothing else, so a row this projection
            // still names exactly once keeps its place; a row it names not at all, or names twice,
            // leaves the selection in hand as it stands.
            is BriefingRoute.Refused ->
                if (view.observedAt == null || ViewRoster(view, generation).resolve(bound) == null) {
                    BriefingChoice.Refused(route.reason)
                } else {
                    chosen = bound
                    BriefingChoice.Named(bound, route)
                }
        }
    }

    /**
     * Opens the terminal for the row the person selected, because it asked for Terminal itself.
     *
     * [position] is the caller's own place in what it was reading, kept for the return and never
     * read here. [detail] records that the request came from the row's detail, so the return reopens
     * it, and [draft] is the unsent draft's destination at this moment, kept as a destination only:
     * no text, attachment or permission to send travels with the visit. [view] and [generation] are
     * the projection and connection generation the caller holds now, so the row is asked for its
     * route again: the answer [select] gave is already old,
     * and a pane this projection no longer places must not be entered. A row from an earlier
     * generation, an ended connection, another boot or connection, a session the projection names
     * twice or not at all, a pane no tab and workspace of its own places, and a projection whose
     * roster timestamp is gone while its readings remain are each refused, and a refusal opens
     * nothing: the row stays the person's to read and no way back is held.
     *
     * Only a ready route holds the anchor and the place, and it is held once: a request that
     * arrives while a visit is in hand is answered [BriefingTerminal.AlreadyVisiting] and changes
     * nothing. No projection is kept here, and nothing is focused, resized, attached to, spawned,
     * connected, sent or replayed; the caller navigates through the path it already owns.
     */
    fun openTerminal(
        view: MobileView,
        generation: Long,
        position: Int,
        detail: Boolean = false,
        draft: InputTarget? = null,
    ): BriefingTerminal {
        if (visiting != null) return BriefingTerminal.AlreadyVisiting
        val bound = chosen ?: return BriefingTerminal.NothingChosen
        return when (val route = BriefingRoute.validate(view, generation, bound)) {
            is BriefingRoute.Ready -> {
                visiting = InHand(route.anchor, position, detail, draft)
                BriefingTerminal.Opened(route)
            }

            is BriefingRoute.Refused -> BriefingTerminal.Refused(route.reason)
        }
    }

    /**
     * Opens the terminal for one roster row [key] drawn in [drawnIn], because a row shortcut asked
     * for Terminal itself at [position].
     *
     * The row is validated by [BriefingRoute.validate] against [view] in [generation] exactly as a
     * tap is, and a refused route binds nothing: the row is chosen only when its route is ready and
     * the caller is about to enter that terminal, so a refusal leaves the selection as it stood and
     * the roster the caller already drew still matches it. A request while a visit is in hand
     * changes nothing, and nothing is focused, resized, attached to, spawned, connected, sent or
     * replayed here.
     */
    fun openTerminalFor(
        view: MobileView,
        generation: Long,
        key: RosterKey,
        drawnIn: Long,
        position: Int,
        detail: Boolean = false,
        draft: InputTarget? = null,
    ): BriefingTerminal {
        if (visiting != null) return BriefingTerminal.AlreadyVisiting
        val bound = RosterSelection(key, drawnIn)
        return when (val route = BriefingRoute.validate(view, generation, bound)) {
            is BriefingRoute.Ready -> {
                chosen = route.anchor.selection
                visiting = InHand(route.anchor, position, detail, draft)
                BriefingTerminal.Opened(route)
            }

            is BriefingRoute.Refused -> BriefingTerminal.Refused(route.reason)
        }
    }

    /** Whether a terminal visit is in hand: the person asked for a terminal and has not returned. */
    fun awaitingReturn(): Boolean = visiting != null

    /**
     * Drops the chosen row and any visit in hand, so a return that restores nothing leaves no stale
     * selection for the next drawing or Terminal request.
     */
    fun forget() {
        chosen = null
        visiting = null
    }

    /**
     * Ends the visit in hand and answers the row it left and the caller's own place, or null when
     * no visit was in hand.
     *
     * The route is the anchor's own [BriefingAnchor.restore], so a row whose pane is gone, is
     * named twice, was replaced by another daemon boot or was chosen in another generation is
     * refused instead of returning the person to a substitute. The row itself stays [selection]:
     * a retained report still names its session, so the roster marks the row the person left and
     * its detail keeps the last observation and its age, while the terminal stays shut.
     *
     * The place is the caller's own, returned exactly as it was handed to [openTerminal] rather
     * than recomputed from the route, so a reading that reordered or retitled its sessions returns
     * the person to where they were reading. The open detail and the draft destination come back
     * unchanged, and the destination is never permission to send: the caller revalidates it before
     * anything leaves. Nothing is replayed either: no request, draft or command follows the return.
     */
    fun back(view: MobileView, generation: Long): BriefingReturn? {
        val returned = visiting ?: return null
        visiting = null
        return BriefingReturn(
            selection = returned.anchor.selection,
            route = returned.anchor.restore(view, generation),
            position = returned.position,
            detail = returned.detail,
            draft = returned.draft,
        )
    }
}
