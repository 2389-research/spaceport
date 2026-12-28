// ABOUTME: Write every frame of one ambient style's loop, as the sidebar draws it, to a packed file.
// ABOUTME: A review page plays the file back, so what it shows is this crate's own geometry.
//! Record one ambient style for a review page:
//!
//! ```text
//! cargo run --release --locked -p spaceport-sidebar --example ambient_frames -- \
//!     lock 232 720 236 lock-tall.bin
//! ```
//!
//! The arguments are the style's config name, the panel's width and height, the
//! height its rows fill from the top, and the file to write.
//!
//! The file is little-endian. A header holds the width, height, clip top, clip
//! bottom and frame count as `u16`. Each frame is a `u16` draw count and its
//! draws. A draw is three bytes and its points: ink (bits 0..3), ornament (bit
//! 3) and quad (bit 4); opacity in 1/400ths; stroke width in 1/16 px. A quad
//! then has its corner and size, and a path a `u8` point count and its points,
//! all as `i16` in 1/16 px.

use spaceport_client::protocol::AgentStatus;
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::{
    Creature, Fleet, LOOP,
    draw::{Draw, Ink, Part},
    study,
};
use std::{error::Error, io::Write};

/// The recorded rate: the page plays it at the loop's own speed.
const FPS: f32 = 30.;

/// The fixed-point steps in one pixel.
const STEPS: f32 = 16.;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [style, width, height, rows, out] = args.as_slice() else {
        return Err("usage: ambient_frames STYLE WIDTH HEIGHT ROWS_HEIGHT OUT".into());
    };
    let ambient: Ambient = serde_json::from_value(serde_json::Value::String(style.clone()))?;
    let scene = study::scene(ambient).ok_or("that style draws no scene")?;
    let (width, height, rows): (f32, f32, f32) = (width.parse()?, height.parse()?, rows.parse()?);
    let bands = [(0., rows)];
    let count = (LOOP * FPS) as u16;
    let mut packed = Vec::new();
    let mut most = 0;
    for index in 0..count {
        let frame = study::frame(
            scene,
            width,
            height,
            f32::from(index) / FPS,
            &bands,
            &fleet(),
        );
        if index == 0 {
            let clip = frame.clip();
            for value in [width, height, clip.y, clip.y + clip.h, f32::from(count)] {
                packed.extend((value.round() as u16).to_le_bytes());
            }
        }
        let draws = frame.draws.get(1..).unwrap_or_default();
        most = most.max(draws.len());
        packed.extend(u16::try_from(draws.len())?.to_le_bytes());
        for draw in draws {
            pack(draw, &mut packed)?;
        }
    }
    std::fs::File::create(out)?.write_all(&packed)?;
    println!(
        "{style}: {count} frames, at most {most} draws, {} bytes",
        packed.len()
    );
    Ok(())
}

/// The mixed cast a fleet-fed style is recorded with.
fn fleet() -> Fleet {
    use AgentStatus::{Blocked, Done, Idle, Working};
    let cast = [
        Blocked, Working, Working, Working, Idle, Idle, Done, Working,
    ];
    Fleet::new(
        cast.into_iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "sample".into(),
                pane: format!("p{index}").into(),
                status,
            })
            .collect(),
    )
}

fn pack(draw: &Draw, out: &mut Vec<u8>) -> Result<(), Box<dyn Error>> {
    let (ink, alpha, width, quad) = match draw {
        Draw::Quad { ink, alpha, .. } => (*ink, *alpha, 0., 1 << 4),
        Draw::Path {
            ink, alpha, width, ..
        } => (*ink, *alpha, *width, 0),
    };
    let ornament = if Part::ORNAMENTALS.contains(&draw.part()) {
        1 << 3
    } else {
        0
    };
    out.push(slot(ink) | ornament | quad);
    out.push((alpha * 400.).round() as u8);
    out.push((width * STEPS).round() as u8);
    match draw {
        Draw::Quad { x, y, w, h, .. } => {
            for value in [x, y, w, h] {
                fixed(*value, out);
            }
        }
        Draw::Path { points, .. } => {
            out.push(u8::try_from(points.len())?);
            for (x, y) in points {
                fixed(*x, out);
                fixed(*y, out);
            }
        }
    }
    Ok(())
}

fn fixed(value: f32, out: &mut Vec<u8>) {
    out.extend(((value * STEPS).round() as i16).to_le_bytes());
}

/// The ink's place in the page's colour list.
fn slot(ink: Ink) -> u8 {
    match ink {
        Ink::Primary => 0,
        Ink::Muted => 1,
        Ink::Blocked => 2,
        Ink::Working => 3,
        Ink::Idle => 4,
        Ink::Done => 5,
        Ink::Unknown => 6,
    }
}
