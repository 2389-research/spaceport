-- ABOUTME: Inspect one local Rex server using the official client's event-only subscription.
-- ABOUTME: Confirm terminal records and layout before publishing a complete observation.
-- Linux can advertise an additional login socket. Never select it for a peer read.
local function primary_listener(listeners)
    local primary
    for _, listener in ipairs(listeners or {}) do
        if listener.primary then
            assert(not primary, "ambiguous Rex listener")
            primary = listener
        else
            assert(listener.transport == "unix" and listener.admission == "login_server",
                "unexpected secondary Rex listener")
        end
    end
    return primary
end

local function identify()
    local expected = rex.args
    local server = rex.call("server.status")
    local version = rex.call("server.version")
    local identity = rex.call("server.whoami")
    local peer = identity.principal
    local listener = primary_listener(server.listeners)
    assert(server.api_revision == 31 and version.api_revision == server.api_revision
        and version.rex_version == "1.0.1", "unsupported Rex server")
    assert(listener
        and listener.transport == "unix" and listener.admission == "peer_credentials"
        and peer and peer.kind == "peer" and peer.transport == "unix", "expected a local Rex peer")
    local pin = expected.principal
    assert(type(pin) == "table" and pin.kind == peer.kind and pin.transport == peer.transport
        and type(peer.uid) == "number" and pin.uid == peer.uid
        and type(peer.gid) == "number" and pin.gid == peer.gid
        and expected.api_revision == server.api_revision and expected.rex_version == version.rex_version
        and identity.account and identity.account ~= "" and expected.account == identity.account
        and server.host_id and server.host_id ~= "" and expected.host_id == server.host_id
        and server.instance_id and server.instance_id ~= "" and expected.instance_id == server.instance_id
        and listener.endpoint and expected.endpoint == listener.endpoint, "Rex observation identity mismatch")
    return {
        account = identity.account, api_revision = server.api_revision, endpoint = listener.endpoint,
        host_id = server.host_id, instance_id = server.instance_id, rex_version = version.rex_version,
        principal = {kind = peer.kind, transport = peer.transport, uid = peer.uid, gid = peer.gid},
    }
end

-- The view provides layer IDs. Only list_blocks includes detached terminals.
local function placements(view)
    local by_id = {}
    for _, window in ipairs(view.windows or {}) do
        for _, layer in ipairs(window.layers or {}) do
            for _, block in ipairs(layer.blocks or {}) do
                assert(not by_id[block.block_id], "duplicate Rex block placement")
                by_id[block.block_id] = {window_id = window.window_id, layer_id = layer.layer_id}
            end
        end
    end
    return by_id
end

local function status(session, block)
    return assert(rex.call("com.superlogical.terminal.program_status", {
        session_id = session.session_id, block_id = block.block_id, args = {},
    }))
end

local function collect()
    local catalog = rex.call("session.list")
    local sessions = {}
    for _, session in ipairs(catalog.sessions or {}) do
        local target = {session_id = session.session_id}
        local view = rex.call("session.view", target)
        assert(view.session_id == session.session_id, "unexpected session")
        local placed = placements(view)
        local members = rex.call("session.list_clients", target)
        local blocks = {}
        for _, block in ipairs(rex.call("session.list_blocks", target).blocks or {}) do
            local row = placed[block.block_id]
            if block.placement == "placed" then
                assert(row and row.window_id == block.window_id, "inconsistent Rex placement")
                placed[block.block_id] = nil
            else
                assert(not row, "unexpected Rex placement")
                row = {}
            end
            row.block_id = block.block_id
            row.creator_name = block.creator_name
            row.host_id = block.host_id
            row.label = block.label
            if block.creator_name == "com.superlogical.terminal" then
                row.status = status(session, block)
            end
            table.insert(blocks, row)
        end
        assert(not next(placed), "incomplete Rex block list")
        table.insert(sessions, {
            blocks = blocks, session_id = session.session_id, label = view.label,
            revision = view.revision, member_count = #(members.clients or {}),
        })
    end
    return sessions
end

-- Status changes do not advance the view revision. Check the whole record set again
-- after collecting every block. Never use event arrival time to order these reads.
local function confirmed(sessions)
    for _, session in ipairs(sessions) do
        for _, block in ipairs(session.blocks) do
            if block.status then
                local latest = status(session, block)
                if assert(rex.json.encode(latest)) ~= assert(rex.json.encode(block.status)) then
                    return false
                end
            end
        end
        local latest = rex.call("session.view", {session_id = session.session_id})
        assert(latest.session_id == session.session_id and latest.revision >= session.revision,
            "unexpected Rex view")
        if latest.revision ~= session.revision then return false end
    end
    local latest = rex.call("session.list").sessions or {}
    if #latest ~= #sessions then return false end
    for index, session in ipairs(sessions) do
        if latest[index].session_id ~= session.session_id then return false end
    end
    return true
end

local function observe(roster)
    for _ = 1, 3 do
        local sessions = collect()
        if confirmed(sessions) then
            roster.sessions = sessions
            return roster
        end
    end
    error("Rex observation did not settle")
end

local initial = identify()
assert(rex.call("session.attach_all", {event_scope = "all"}))
if not rex.args.watch then return observe(initial) end

-- On revision 31, rex.on and rex.wait join sessions. A timer keeps observation passive.
-- Rex coalesces missed ticks, so a slow read never queues a backlog of refreshes.
local function publish(identity)
    local text = assert(rex.json.encode(observe(identity)))
    print(text)
end

publish(initial)
rex.every(1, function() publish(identify()) end)
