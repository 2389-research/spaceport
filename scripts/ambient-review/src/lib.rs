// ABOUTME: Run Spaceport's ambient styles in a web page, from the same Rust the sidebar draws with.
// ABOUTME: The page asks for a frame of a style and reads its shapes back from one buffer.
#![allow(dead_code, unused_imports, clippy::all)]

// The drawing code names these crates; this one stands in for the few types it takes from them.
extern crate self as gpui;
extern crate self as spaceport_client;
extern crate self as spaceport_settings;

include!(concat!(env!("OUT_DIR"), "/styles.rs"));
include!(concat!(env!("OUT_DIR"), "/contrast.rs"));

pub type SharedString = String;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AmbientOrnaments {
    #[default]
    All,
    None,
}

pub mod protocol {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum AgentStatus {
        Idle,
        Working,
        Blocked,
        Done,
        Unknown,
    }
}

include!(concat!(env!("OUT_DIR"), "/ambient.rs"));

use ambient::draw::{Draw, Ink, Part};
use ambient::study::{self, Scene};
use protocol::AgentStatus;
use std::cell::RefCell;

thread_local! {
    static SHAPES: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static AGENTS: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The style list as JSON: each style's config name and its own colours.
#[unsafe(no_mangle)]
pub extern "C" fn styles() -> usize {
    let rows: Vec<String> = Ambient::ALL
        .iter()
        .filter_map(|&style| study::scene(style).map(|scene| (style, scene)))
        .map(|(style, scene)| {
            let inks = match scene {
                Scene::Study(study) => {
                    let palette = ambient::palette::of(study);
                    format!(
                        "[[{},{}],[{},{}]]",
                        palette.dark.primary, palette.dark.muted, palette.light.primary, palette.light.muted
                    )
                }
                _ => "null".into(),
            };
            format!("{{\"id\":\"{}\",\"inks\":{inks}}}", style.as_str())
        })
        .collect();
    TEXT.with_borrow_mut(|text| {
        *text = format!("[{}]", rows.join(","));
        text.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn text() -> *const u8 {
    TEXT.with_borrow(|text| text.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn shapes() -> *const f32 {
    SHAPES.with_borrow(|shapes| shapes.as_ptr())
}

/// Room for `count` agents, four numbers each: the number its pane is named by,
/// its state, the state it came from or -1, and the seconds since. The page
/// writes them here before it asks for a frame.
#[unsafe(no_mangle)]
pub extern "C" fn agents(count: usize) -> *mut f32 {
    AGENTS.with_borrow_mut(|agents| {
        agents.clear();
        agents.resize(count * 4, 0.);
        agents.as_mut_ptr()
    })
}

fn status(number: f32) -> AgentStatus {
    match number as usize {
        0 => AgentStatus::Blocked,
        1 => AgentStatus::Working,
        2 => AgentStatus::Idle,
        3 => AgentStatus::Done,
        _ => AgentStatus::Unknown,
    }
}

#[cfg_attr(not(reactive), allow(unused_variables))]
fn fleet_of(agents: &[f32], load: f32) -> ambient::Fleet {
    let fleet = ambient::Fleet::new(
        agents
            .chunks_exact(4)
            .map(|agent| ambient::Creature {
                endpoint: "sample".into(),
                pane: format!("p{}", agent[0]).into(),
                status: status(agent[1]),
            })
            .collect(),
    );
    #[cfg(reactive)]
    let fleet = fleet.among(ambient::fleet::Surroundings {
        load,
        turns: agents
            .chunks_exact(4)
            .map(|agent| {
                Some(ambient::fleet::Turn {
                    from: (agent[2] >= 0.).then(|| status(agent[2])),
                    age: agent[3],
                })
            })
            .collect(),
    });
    fleet
}

/// One frame of style `index` in a `w` by `h` panel whose rows fill it down to
/// `rows`. Answers how many numbers it wrote: the gap's top and bottom and the
/// number of shapes, then for each shape its ink (plus 8 for an ornament and 16
/// for a rectangle), its opacity, its width, how many points it has, and those.
#[unsafe(no_mangle)]
pub extern "C" fn frame(
    index: usize,
    w: f32,
    h: f32,
    rows: f32,
    seconds: f32,
    load: f32,
) -> usize {
    let scene = Ambient::ALL.iter().filter_map(|&style| study::scene(style)).nth(index);
    let Some(scene) = scene else {
        return 0;
    };
    let fleet = AGENTS.with_borrow(|agents| fleet_of(agents, load));
    let bands = if rows > 0. { vec![(0., rows)] } else { Vec::new() };
    let frame = study::frame(scene, w, h, seconds, &bands, &fleet);
    let clip = frame.clip();
    SHAPES.with_borrow_mut(|out| {
        out.clear();
        let shapes = frame.draws.get(1..).unwrap_or_default();
        out.extend([clip.y, clip.y + clip.h, shapes.len() as f32]);
        for draw in shapes {
            let ornament = if Part::ORNAMENTALS.contains(&draw.part()) { 8. } else { 0. };
            match draw {
                Draw::Quad { x, y, w, h, ink, alpha, .. } => {
                    out.extend([slot(*ink) + ornament + 16., *alpha, 0., 2., *x, *y, *w, *h]);
                }
                Draw::Path { points, width, ink, alpha, .. } => {
                    out.extend([slot(*ink) + ornament, *alpha, *width, points.len() as f32]);
                    out.extend(points.iter().flat_map(|&(x, y)| [x, y]));
                }
            }
        }
        out.len()
    })
}

/// The ink's place in the page's colour list.
fn slot(ink: Ink) -> f32 {
    match ink {
        Ink::Primary => 0.,
        Ink::Muted => 1.,
        Ink::Blocked => 2.,
        Ink::Working => 3.,
        Ink::Idle => 4.,
        Ink::Done => 5.,
        Ink::Unknown => 6.,
    }
}
