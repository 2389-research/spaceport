// ABOUTME: Inspect the method names advertised by the installed Rex CLI.
// ABOUTME: Keep only calls used by passive observation and discard examples.
use serde::{Deserialize, Serialize};

use crate::{Error, MAX_ROSTER_BYTES, Object, Result, TERMINAL};

const SERVER_METHODS: &[&str] = &[
    "server.status",
    "server.version",
    "server.whoami",
    "session.attach_all",
    "session.list",
    "session.list_blocks",
    "session.list_clients",
    "session.view",
];
pub(super) const STATUS: &str = "com.superlogical.terminal.program_status";

#[derive(Serialize)]
pub struct RosterApi(Methods);

#[derive(Deserialize, Serialize)]
struct Methods {
    block_types: Vec<Object<BlockType>>,
    methods: Vec<Object<Method>>,
}

#[derive(Deserialize, Serialize)]
struct BlockType {
    creator: String,
    methods: Vec<Object<Method>>,
}

#[derive(Deserialize, Serialize)]
struct Method {
    invoke: Object<Invocation>,
    name: String,
}

#[derive(Deserialize, Serialize)]
struct Invocation {
    method: String,
}

impl RosterApi {
    /// Parse `rex api list --json`. Advertisement alone cannot establish authorization.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_ROSTER_BYTES {
            return Err(Error::TooLarge);
        }
        let Object(mut api): Object<Methods> = serde_json::from_slice(bytes)?;
        // Lua invokes a fully qualified route, even for methods in a creator's own catalog.
        for route in SERVER_METHODS.iter().copied().chain([STATUS]) {
            let blocks = api.block_types.iter().flat_map(|Object(b)| &b.methods);
            if api
                .methods
                .iter()
                .chain(blocks)
                .filter(|Object(m)| m.invoke.0.method == route)
                .nth(1)
                .is_some()
            {
                return Err(Error::AmbiguousMethod(route));
            }
        }
        for &method in SERVER_METHODS {
            check_call(&api.methods, method, method)?;
        }
        api.methods
            .retain(|Object(m)| SERVER_METHODS.contains(&m.name.as_str()));
        api.block_types
            .retain(|Object(block)| block.creator == TERMINAL);
        let terminal = match api.block_types.as_mut_slice() {
            [] => return Err(Error::MissingMethod(STATUS)),
            [Object(terminal)] => terminal,
            _ => return Err(Error::AmbiguousMethod(STATUS)),
        };
        check_call(&terminal.methods, "program_status", STATUS)?;
        terminal
            .methods
            .retain(|Object(m)| m.invoke.0.method == STATUS);
        Ok(Self(api))
    }
}

fn check_call(methods: &[Object<Method>], name: &str, qualified: &'static str) -> Result<()> {
    let mut found = false;
    for Object(method) in methods {
        let named = method.name == name;
        let routed = method.invoke.0.method == qualified;
        if named != routed {
            return Err(Error::AmbiguousMethod(qualified));
        }
        found |= named;
    }
    if !found {
        return Err(Error::MissingMethod(qualified));
    }
    Ok(())
}
