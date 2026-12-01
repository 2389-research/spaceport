//! Which agent a process is: the app it reports being, the name it carries,
//! or — when a runtime such as `node` is what carries it — the script that
//! runtime runs.

use super::AgentKind;

/// Runtimes that run an agent's script rather than being one.
const RUNTIMES: &[&str] = &["bun", "deno", "node", "nodejs"];
/// Runtime options whose value is the next argument, not the script.
const VALUED: &[&str] = &[
    "--conditions",
    "--config",
    "--env-file",
    "--experimental-loader",
    "--import",
    "--inspect-port",
    "--loader",
    "--preload",
    "--require",
    "--title",
    "-C",
    "-r",
];
/// Options after which the runtime runs code from the command line, so no
/// script follows.
const INLINE: &[&str] = &["--eval", "--print", "-e", "-p"];
/// Packages whose entry point is not named after the agent, such as Claude
/// Code's `cli.js`, found by their folder.
const PACKAGES: &[(&str, AgentKind)] = &[
    ("@anthropic-ai/claude-code", AgentKind::Claude),
    ("@github/copilot", AgentKind::Copilot),
    ("@letta-ai/letta-code", AgentKind::Letta),
    ("@openai/codex", AgentKind::Codex),
    ("@qwen-code/qwen-code", AgentKind::Qwen),
    ("mastracode", AgentKind::Mastracode),
    ("opencode-ai", AgentKind::Opencode),
];
/// The longer names agents and their tools report, beside [`AgentKind::name`].
const LONG_NAMES: &[(&str, &str)] = &[
    ("antigravity", "agy"),
    ("antigravity-cli", "agy"),
    ("claude-code", "claude"),
    ("cursor-agent", "cursor"),
    ("devin-cli", "devin"),
    ("ghcs", "copilot"),
    ("github-copilot", "copilot"),
    ("grok-build", "grok"),
    ("hermes-agent", "hermes"),
    ("kilo-code", "kilo"),
    ("kimi-code", "kimi"),
    ("letta-code", "letta"),
    ("mastra-code", "mastracode"),
    ("open-code", "opencode"),
    ("opencode2", "opencode"),
    ("qoder", "qodercli"),
    ("qodercn", "qodercli"),
    ("qoderclicn", "qodercli"),
    ("qwen-code", "qwen"),
];

impl AgentKind {
    /// The agent a terminal runs: the app it reports being, else the agent
    /// its own name is, else the agent a runtime such as `node` is running
    /// the script of. Shells and other programs are none.
    ///
    /// `reporter` is the app name a terminal reports for itself, as OSC
    /// 7501's `app` carries; a listening-port scan has none and names the
    /// process instead.
    pub fn identify(reporter: Option<&str>, name: &str, argv: &[String]) -> Option<Self> {
        if let Some(kind) = reporter.and_then(named) {
            return Some(kind);
        }
        let program = argv.first().map_or(name, String::as_str);
        if let Some(kind) = named(program).or_else(|| named(name)) {
            return Some(kind);
        }
        let runtime = base(program).to_ascii_lowercase();
        if !RUNTIMES.contains(&runtime.as_str()) {
            return None;
        }
        // `bun run x.js` and `deno run x.js`; to Node, `run` is a script.
        let script = script(argv, !matches!(runtime.as_str(), "node" | "nodejs"))?;
        package(script).or_else(|| named(script))
    }
}

/// The kind a program's name is: Herdr's own name for it, or a longer one a
/// program reports.
fn named(name: &str) -> Option<AgentKind> {
    let name = base(name).to_ascii_lowercase();
    if let Some(kind) = AgentKind::parse(&name) {
        return Some(kind);
    }
    let (_, short) = LONG_NAMES.iter().find(|(long, _)| *long == name)?;
    AgentKind::parse(short)
}

/// The script a runtime's command line runs: the first argument that is
/// neither an option nor an option's value, past a leading `run` when the
/// runtime takes `subcommand`s.
fn script(argv: &[String], subcommand: bool) -> Option<&str> {
    let mut args = argv.iter().skip(1);
    let mut first = true;
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') {
            if subcommand && first && arg == "run" {
                first = false;
                continue;
            }
            return Some(arg);
        }
        if INLINE.contains(&arg.as_str()) {
            return None;
        }
        if VALUED.contains(&arg.as_str()) {
            args.next();
        }
    }
    None
}

/// The agent whose package folder holds `script`.
fn package(script: &str) -> Option<AgentKind> {
    let script = script.replace('\\', "/");
    PACKAGES
        .iter()
        .find(|(folder, _)| script.contains(&format!("/node_modules/{folder}/")))
        .map(|(_, kind)| *kind)
}

/// A program's name without its folder, a login shell's leading dash, or a
/// Windows or script extension.
fn base(name: &str) -> &str {
    let name = name.trim();
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let name = name.trim_start_matches('-');
    [".exe", ".cmd", ".js", ".mjs", ".cjs"]
        .iter()
        .find_map(|extension| {
            let cut = name.len().checked_sub(extension.len())?;
            name.get(cut..)
                .filter(|tail| tail.eq_ignore_ascii_case(extension))
                .and_then(|_| name.get(..cut))
        })
        .unwrap_or(name)
}

#[cfg(test)]
mod tests;
