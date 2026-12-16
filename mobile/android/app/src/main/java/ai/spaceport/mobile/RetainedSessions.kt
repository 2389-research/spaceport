// ABOUTME: Predicts which retained Android session an open retires, before the map changes.
// ABOUTME: Keeps the least-recently-used rule and the retention cap in one testable place.
package ai.spaceport.mobile

/**
 * When an open retires a retained session.
 *
 * The retained map is insertion ordered and `MainActivity.openNow` moves the opened host to the
 * newest end before it evicts, so the host the open retires is decided by the order as it stands
 * before that edit. This reads that order; the caller performs the edit.
 */
internal object RetainedSessions {
    /**
     * Retained sessions kept connected. Opening one past this retires the least recently used, and
     * the eviction question names this count, so the two cannot disagree.
     */
    const val CAPACITY = 2

    /**
     * The host an open of [opened] retires, or null when every retained host still fits.
     *
     * [order] is the retained order, oldest first, as it stands before the open. Reopening a
     * retained host moves it to the newest end: that open retires nothing, and the host stops being
     * the oldest. [order] is only read.
     */
    fun <T : Any> evicted(order: Collection<T>, opened: T): T? =
        if (order.size < CAPACITY || opened in order) null else order.first()
}
