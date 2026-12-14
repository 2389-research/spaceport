# ABOUTME: Select machine-readable shapes and controlled status events from a private Rex fixture.
# ABOUTME: Strip examples, descriptions, process IDs and real session and block IDs.
def schema: with_entries(select(.key | endswith("_schema")))
  | walk(if type=="object" then del(.description) else . end);
def record: del(.owner);
def snapshot: .records |= map(record);
def sid: if . == $session then "session:fixture" elif . == $second then "session:second" else error("unexpected session") end;
{
  schemas: ([$methods[0].methods[] | select(.name=="server.version" or .name=="session.attach_all" or .name=="data.connect")] +
    [$status[0]] | map({key:.invoke.method, value:schema}) | from_entries),
  results: {
    "server.version": $version[0],
    "session.attach_all": ($roster[0] | .sessions[].session_id |= sid),
    "com.superlogical.terminal.program_status": ($before[0] | snapshot)
  },
  events: [$events[] | select(.type=="session_event" and .payload.event.type=="block_event"
    and .payload.event.payload.creator_name=="com.superlogical.terminal"
    and .payload.event.payload.block_id==$block
    and (.payload.event.payload.name | startswith("program_status_")))
    | .payload.session_id |= sid
    | .payload.event.payload.block_id = "block:fixture"
    | if .payload.event.payload.payload.record then .payload.event.payload.payload.record |= record else . end],
  after: ($after[0] | snapshot),
  lua_empty: ($lua[0].sessions[] | select(.session_id==$second) | .blocks[].status),
  api: $api[0]
}
