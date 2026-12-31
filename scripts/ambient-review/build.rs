// ABOUTME: Collect the ambient drawing code from a Spaceport checkout so it can build for the web.
// ABOUTME: AMBIENT_SOURCE names the checkout; its files are used as they are, less the parts that take the pointer.
use std::{env, fs, path::Path};

/// The modules a frame is made from. The rest of the layer needs a window.
const MODULES: [&str; 16] = [
    "alien", "beacon", "bench", "census", "draw", "duty_cycle", "exo", "far_reach", "fleet", "garden",
    "nearfield", "night_shift", "palette", "readouts", "stage", "study",
];

fn main() {
    println!("cargo:rerun-if-env-changed=AMBIENT_SOURCE");
    let source = env::var("AMBIENT_SOURCE").expect("set AMBIENT_SOURCE to a Spaceport checkout");
    let crates = Path::new(&source).join("crates");
    let ambient = crates.join("spaceport-sidebar/src/ambient");
    let settings = crates.join("spaceport-settings/src");
    println!("cargo:rerun-if-changed={}", ambient.display());
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let out = Path::new(&out);

    // A copy, so each module finds its own children beside it as it does in the crate.
    let tree = out.join("ambient");
    let _ = fs::remove_dir_all(&tree);
    copy(&ambient, &tree);
    // The files that take the pointer need a window, so each is left out of the
    // scene it belongs to. An older checkout has only some of them.
    for (scene, file, name) in [
        ("garden", "playfield", "Playfield"),
        ("fleet", "press", "RippleField"),
        ("momentum", "hand", "Momentum"),
    ] {
        let path = tree.join(format!("{scene}.rs"));
        if let Ok(text) = fs::read_to_string(&path) {
            let text = text
                .replace(&format!("pub use {file}::{name};"), "")
                .replace(&format!("mod {file};"), "");
            fs::write(path, text).expect("write the scene");
        }
    }

    // A checkout from before the styles reacted to anything has no surroundings.
    println!("cargo:rustc-check-cfg=cfg(reactive)");
    let fleet = fs::read_to_string(ambient.join("fleet.rs")).expect("the fleet");
    if fleet.contains("pub struct Surroundings") {
        println!("cargo:rustc-cfg=reactive");
    }

    // The layer's own constants, as `ambient.rs` declares them.
    let mut root = String::from(
        "pub const LOOP: f32 = 12.;\npub const MAX_ALPHA: f32 = 0.6;\npub const FLOOR: f32 = 0.05;\n\
         pub use self::draw::{Clip, Draw, Frame};\npub use self::fleet::{Creature, Fleet, FleetCounts};\n",
    );
    // An older checkout lacks the modules that came later.
    for module in MODULES.into_iter().chain(["herald", "momentum", "space", "strain"]) {
        if tree.join(format!("{module}.rs")).exists() {
            root += &format!("pub mod {module};\n");
        }
    }
    fs::write(tree.join("root.rs"), root).expect("write the root");
    let line = format!("#[path = {:?}]\npub mod ambient;\n", tree.join("root.rs"));
    fs::write(out.join("ambient.rs"), line).expect("write the ambient module");

    // The style list, without the serde attributes its config spelling needs.
    let styles = fs::read_to_string(settings.join("sidebar_style.rs")).expect("the styles");
    let list = cut(&styles, "pub enum Ambient {") + "\n" + &cut(&styles, "impl Ambient {");
    let list: String = list
        .lines()
        .filter(|line| !line.trim_start().starts_with("#[serde"))
        .map(|line| format!("{line}\n"))
        .collect();
    let list = format!("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\n{list}");
    fs::write(out.join("styles.rs"), list).expect("write the styles");
    let contrast = settings.join("contrast.rs");
    let line = format!("#[path = {contrast:?}]\npub mod contrast;\n");
    fs::write(out.join("contrast.rs"), line).expect("write the contrast module");
}

/// The item that starts with `head`, through its closing brace.
fn cut(text: &str, head: &str) -> String {
    let from = text.find(head).unwrap_or_else(|| panic!("no `{head}`"));
    let rest = &text[from..];
    let end = rest.find("\n}\n").expect("the item closes") + 3;
    rest[..end].to_owned()
}

/// Every file under `from`, at the same place under `to`.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("make the folder");
    for entry in fs::read_dir(from).expect("read the folder").flatten() {
        let (path, to) = (entry.path(), to.join(entry.file_name()));
        if path.is_dir() {
            copy(&path, &to);
        } else {
            fs::copy(&path, &to).expect("copy the file");
        }
    }
}
