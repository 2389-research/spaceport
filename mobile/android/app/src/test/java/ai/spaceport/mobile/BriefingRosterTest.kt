// ABOUTME: Decodes the shared synthetic Briefing roster fixture into the generated readings.
// ABOUTME: Checks the refusal rules and the published vocabulary on the Rust tests' own cases.
package ai.spaceport.mobile

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobileReading

/**
 * The fixture at `mobile/rust/tests/fixtures/briefing-roster.json`. Every host,
 * boot, pane, status and time in it is invented, and the Rust projection test
 * and the Apple test read the same cases.
 *
 * The published side is the generated [MobileAgentObservation] the phone hands
 * to its agent list, so a field renamed in Rust fails to decode here rather
 * than reading as something else.
 */
class BriefingRosterTest {
    /** The published words each closed vocabulary maps to, so a renamed case
     * fails here instead of reading as something else. */
    private val readingByWord =
        mapOf("reported" to MobileReading.REPORTED, "offline" to MobileReading.OFFLINE)
    private val coverageByWord =
        mapOf("none" to MobileCoverage.NONE, "retained" to MobileCoverage.RETAINED)

    @Test
    fun theFixturesEmptyHostPublishesNoReading() {
        val one =
            fixture().member("cases").values().map(::briefingCase)
                .first { it.id == "an-empty-host-names-no-session" }
        // An empty host is present rather than absent, so a reader that only
        // checks for a missing host would publish over it. The case must
        // really name an empty host and list a session that could otherwise
        // publish.
        assertEquals(one.id, "", one.host)
        assertTrue(one.id, one.boot.isNotEmpty())
        assertTrue(one.id, one.agents.any { it.pane.isNotEmpty() })
        assertTrue(one.id, one.expect.isEmpty())
        assertTrue(one.id, readings(one).isEmpty())
    }

    @Test
    fun theFixturesEmptyPanePublishesNoReading() {
        val one =
            fixture().member("cases").values().map(::briefingCase)
                .first { it.id == "an-empty-pane-names-no-session" }
        // The case proves nothing about an unnamed pane unless it really lists
        // one.
        assertTrue("the case lists an empty pane", one.agents.any { it.pane.isEmpty() })
        val published = readings(one)
        assertEquals(one.id, one.expect.map { it.pane }, published.map { it.paneId })
        assertTrue(one.id, published.none { it.paneId.isEmpty() })
    }

    @Test
    fun everyRecordedCasePublishesTheReadingsItExpects() {
        val cases = fixture().member("cases").values().map(::briefingCase)
        assertTrue("the fixture records no case", cases.isNotEmpty())
        for (one in cases) {
            val published = readings(one)
            assertEquals(one.id, one.expect.size, published.size)
            for ((reading, expected) in published.zip(one.expect)) {
                assertEquals(one.id, one.host, reading.host)
                assertEquals(one.id, one.boot, reading.bootId)
                assertEquals(one.id, expected.pane, reading.paneId)
                assertEquals(one.id, expected.status, reading.status)
                assertEquals(one.id, expected.stateChangeSeq, reading.stateChangeSeq)
                assertEquals(one.id, expected.revision, reading.revision)
                assertEquals(one.id, expected.observedAtMs, reading.observedAtMs)
                assertEquals(one.id, expected.lastSeenMs, reading.lastSeenMs)
                assertEquals(one.id, readingByWord[expected.reading], reading.reading)
                assertEquals(one.id, coverageByWord[expected.coverage], reading.coverage)
            }
        }
    }

    /**
     * What the phone publishes for one case: a session that names no host, an
     * empty one, or no daemon boot names nothing, so it publishes no reading at
     * all, an entry that names no pane names no session either, and a pane the
     * case lists twice names two readings of one session, so neither listing
     * publishes one.
     */
    private fun readings(one: BriefingCase): List<MobileAgentObservation> {
        val host = one.host?.takeIf { it.isNotEmpty() } ?: return emptyList()
        if (one.boot.isEmpty()) return emptyList()
        val reading = if (one.disconnected) MobileReading.OFFLINE else MobileReading.REPORTED
        val listings = mutableMapOf<String, Int>()
        for (agent in one.agents) {
            if (agent.pane.isNotEmpty()) listings[agent.pane] = (listings[agent.pane] ?: 0) + 1
        }
        // A pane id names a session only inside one daemon of one host, and an
        // empty one names no pane the daemon could have listed.
        return one.agents
            .filter { it.pane.isNotEmpty() && (listings[it.pane] ?: 0) <= 1 }
            .map { agent ->
                MobileAgentObservation(
                    host = host,
                    bootId = one.boot,
                    paneId = agent.pane,
                    stateChangeSeq = agent.stateChangeSeq,
                    revision = one.revision,
                    status = agent.status,
                    reading = reading,
                    coverage = MobileCoverage.NONE,
                    observedAtMs = one.observedAtMs,
                    lastSeenMs = one.observedAtMs,
                )
            }
    }
}

/** One recorded case, as the fixture spells it. */
private data class BriefingCase(
    val id: String,
    val host: String?,
    val boot: String,
    val revision: ULong,
    val observedAtMs: ULong,
    val disconnected: Boolean,
    val agents: List<BriefingAgent>,
    val expect: List<BriefingReading>,
)

/** One agent session the daemon listed in a case. */
private data class BriefingAgent(val pane: String, val status: String, val stateChangeSeq: ULong)

/** One reading a case expects the phone to publish, without its host and boot. */
private data class BriefingReading(
    val pane: String,
    val status: String,
    val stateChangeSeq: ULong,
    val revision: ULong,
    val reading: String,
    val coverage: String,
    val observedAtMs: ULong,
    val lastSeenMs: ULong,
)

private fun briefingCase(json: Any?): BriefingCase =
    BriefingCase(
        id = json.member("id").word(),
        host = json.member("host") as String?,
        boot = json.member("boot").word(),
        revision = json.member("revision").whole(),
        observedAtMs = json.member("observed_at_ms").whole(),
        disconnected = json.member("disconnected").flag(),
        agents =
            json.member("agents").values().map { agent ->
                BriefingAgent(
                    pane = agent.member("pane").word(),
                    status = agent.member("status").word(),
                    stateChangeSeq = agent.member("state_change_seq").whole(),
                )
            },
        expect =
            json.member("expect").values().map { reading ->
                BriefingReading(
                    pane = reading.member("pane").word(),
                    status = reading.member("status").word(),
                    stateChangeSeq = reading.member("state_change_seq").whole(),
                    revision = reading.member("revision").whole(),
                    reading = reading.member("reading").word(),
                    coverage = reading.member("coverage").word(),
                    observedAtMs = reading.member("observed_at_ms").whole(),
                    lastSeenMs = reading.member("last_seen_ms").whole(),
                )
            },
    )

/**
 * The fixture's cases, decoded. Gradle runs a unit test from the module
 * directory, so the search walks up to the checkout that holds `mobile/`.
 */
private fun fixture(): Any? {
    val relative = "mobile/rust/tests/fixtures/briefing-roster.json"
    var root: File? = File("").absoluteFile
    while (root != null && !File(root, relative).isFile) root = root.parentFile
    val file = root?.let { File(it, relative) }
    assumeTrue("the shared briefing fixture is not readable from this test host: $relative", file != null)
    return file?.let { readJson(it.readText()) }
}

private fun Any?.member(name: String): Any? {
    val members = this as? Map<*, *> ?: error("the fixture's JSON holds no object for $name")
    require(members.containsKey(name)) { "the fixture does not record $name" }
    return members[name]
}

private fun Any?.values(): List<Any?> = this as? List<*> ?: error("the fixture's JSON holds no list here")

private fun Any?.word(): String = this as? String ?: error("the fixture's JSON holds no text here")

/** The fixture's numbers are whole counts, IDs, revisions and times. */
private fun Any?.whole(): ULong = (this as? Long)?.toULong() ?: error("the fixture's JSON holds no count here")

private fun Any?.flag(): Boolean = this as? Boolean ?: error("the fixture's JSON holds no flag here")

/**
 * The fixture's JSON as plain Kotlin values: `null`, a string, a [Long], a
 * [Boolean], a list, or an object keyed by name. Android's `org.json` answers
 * only on a device, so a unit test reads the shared file itself.
 */
private fun readJson(text: String): Any? {
    val reader = JsonReader(text)
    val value = reader.value()
    reader.skipSpace()
    require(reader.atEnd()) { "the fixture keeps text after its JSON" }
    return value
}

private class JsonReader(private val text: String) {
    private var at = 0

    fun atEnd(): Boolean = at == text.length

    fun skipSpace() {
        while (at < text.length && text[at].isWhitespace()) at++
    }

    fun value(): Any? {
        skipSpace()
        require(at < text.length) { "the fixture's JSON ends early" }
        return when (val mark = text[at]) {
            '{' -> obj()
            '[' -> list()
            '"' -> string()
            't' -> literal("true")
            'f' -> literal("false")
            'n' -> literal("null")
            else -> {
                require(mark == '-' || mark.isDigit()) { "the fixture's JSON holds an unexpected $mark at $at" }
                number()
            }
        }
    }

    private fun obj(): Map<String, Any?> {
        val members = LinkedHashMap<String, Any?>()
        at++
        skipSpace()
        if (at < text.length && text[at] == '}') {
            at++
            return members
        }
        while (true) {
            skipSpace()
            require(at < text.length && text[at] == '"') { "the fixture's JSON wants a member name at $at" }
            val name = string()
            skipSpace()
            require(at < text.length && text[at] == ':') { "the fixture's JSON wants a colon after $name" }
            at++
            members[name] = value()
            skipSpace()
            require(at < text.length) { "the fixture's JSON ends inside an object" }
            if (text[at] == ',') {
                at++
                continue
            }
            require(text[at] == '}') { "the fixture's JSON wants a comma or a closing brace at $at" }
            at++
            return members
        }
    }

    private fun list(): List<Any?> {
        val items = mutableListOf<Any?>()
        at++
        skipSpace()
        if (at < text.length && text[at] == ']') {
            at++
            return items
        }
        while (true) {
            items.add(value())
            skipSpace()
            require(at < text.length) { "the fixture's JSON ends inside a list" }
            if (text[at] == ',') {
                at++
                continue
            }
            require(text[at] == ']') { "the fixture's JSON wants a comma or a closing bracket at $at" }
            at++
            return items
        }
    }

    private fun string(): String {
        at++
        val word = StringBuilder()
        while (true) {
            require(at < text.length) { "the fixture's JSON ends inside a string" }
            when (val mark = text[at]) {
                '"' -> {
                    at++
                    return word.toString()
                }
                '\\' -> word.append(escaped())
                else -> {
                    word.append(mark)
                    at++
                }
            }
        }
    }

    private fun escaped(): Char {
        at++
        require(at < text.length) { "the fixture's JSON ends after a backslash" }
        val mark = text[at]
        at++
        return when (mark) {
            '"' -> '"'
            '\\' -> '\\'
            '/' -> '/'
            'b' -> '\b'
            'f' -> '\u000C'
            'n' -> '\n'
            'r' -> '\r'
            't' -> '\t'
            'u' -> {
                require(at + 4 <= text.length) { "the fixture's JSON ends inside an escape" }
                val code = text.substring(at, at + 4).toIntOrNull(16)
                require(code != null) { "the fixture's JSON holds a broken escape at $at" }
                at += 4
                code.toChar()
            }
            else -> error("the fixture's JSON holds an unexpected escape $mark at $at")
        }
    }

    private fun literal(word: String): Any? {
        require(text.startsWith(word, at)) { "the fixture's JSON holds an unexpected word at $at" }
        at += word.length
        return when (word) {
            "true" -> true
            "false" -> false
            else -> null
        }
    }

    private fun number(): Long {
        val start = at
        if (text[at] == '-') at++
        while (at < text.length && text[at].isDigit()) at++
        return text.substring(start, at).toLongOrNull()
            ?: error("the fixture's JSON holds a number this test cannot read at $start")
    }
}
