// ABOUTME: Bind the leaves of a Rex split tree to the blocks listed in that layer.
// ABOUTME: Keep the server's tab order, focus and window-relative pane coordinates.
use super::{Object, Scan, View};
use crate::{Error, MAX_ROSTER_BYTES, Placement, Result};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
pub(super) struct Node {
    rect: [f32; 4],
    block_id: Option<String>,
    split: Option<Box<Object<Split>>>,
}

#[derive(Deserialize)]
struct Split {
    direction: Direction,
    ratio: f32,
    before: Object<Node>,
    after: Object<Node>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Horizontal,
    Vertical,
}

pub(super) struct Location<'a> {
    pub(super) creator: Option<&'a str>,
    pub(super) layer: &'a str,
    pub(super) placement: Placement,
    pub(super) window: &'a str,
}

impl Node {
    fn leaves<'a>(
        &'a self,
        expected: [f32; 4],
        leaves: &mut HashMap<&'a str, [f32; 4]>,
    ) -> Result<()> {
        let [x, y, width, height] = self.rect;
        // Limit roundoff from the server's double-precision split coordinates.
        const EPSILON: f32 = 4. * f32::EPSILON;
        if x < 0.
            || y < 0.
            || width <= 0.
            || height <= 0.
            || x + width > 1. + EPSILON
            || y + height > 1. + EPSILON
            || self
                .rect
                .into_iter()
                .zip(expected)
                .any(|(a, b)| !b.is_finite() || (a - b).abs() > EPSILON)
        {
            return Err(Error::Identity);
        }
        match (&self.block_id, self.split.as_deref()) {
            (Some(id), None) if leaves.insert(id, self.rect).is_none() => Ok(()),
            (None, Some(Object(split))) if split.ratio > 0. && split.ratio < 1. => {
                let axis = match split.direction {
                    Direction::Horizontal => 0,
                    Direction::Vertical => 1,
                };
                let mut before = self.rect;
                let mut after = self.rect;
                before[axis + 2] *= split.ratio;
                after[axis] += before[axis + 2];
                after[axis + 2] -= before[axis + 2];
                split.before.0.leaves(before, leaves)?;
                split.after.0.leaves(after, leaves)
            }
            _ => Err(Error::Identity),
        }
    }
}

impl View {
    pub(super) fn placements(&self, scan: &mut Scan) -> Result<HashMap<&str, Location<'_>>> {
        let mut placements = HashMap::new();
        let mut windows = HashSet::new();
        let mut layers = HashSet::new();
        for (window_index, Object(window)) in self.windows.iter().flatten().enumerate() {
            let window_id = window.window_id.as_str();
            if !windows.insert(window_id) {
                return Err(Error::Identity);
            }
            for (layer_index, Object(layer)) in window.layers.iter().enumerate() {
                if !layers.insert(&layer.layer_id) {
                    return Err(Error::Identity);
                }
                let mut leaves = HashMap::new();
                if let Some(Object(node)) = &layer.layout {
                    node.leaves(layer.bounds, &mut leaves)?;
                }
                for Object(block) in layer.blocks.iter().flatten() {
                    let id = block.block_id.as_str();
                    // Bound labels shared by many blocks before cloning them.
                    scan.bytes += layer.layer_id.len() + window.label.len();
                    if scan.bytes > MAX_ROSTER_BYTES {
                        return Err(Error::TooLarge);
                    }
                    let placement = Placement {
                        active_window: self.active_window_id.as_deref() == Some(window_id),
                        focused: window.focused_block_id.as_deref() == Some(id),
                        layer_index,
                        rect: leaves.remove(id).ok_or(Error::Identity)?,
                        window_index,
                        window_label: window.label.clone(),
                    };
                    let location = Location {
                        creator: block.creator_name.as_deref(),
                        layer: &layer.layer_id,
                        placement,
                        window: window_id,
                    };
                    if placements.insert(id, location).is_some() {
                        return Err(Error::Identity);
                    }
                }
                if !leaves.is_empty() {
                    return Err(Error::Identity);
                }
            }
            if let Some(id) = window.focused_block_id.as_deref()
                && placements
                    .get(id)
                    .is_none_or(|pane| pane.window != window_id)
            {
                return Err(Error::Identity);
            }
        }
        if let Some(id) = self.active_window_id.as_deref()
            && !windows.contains(id)
        {
            return Err(Error::Identity);
        }
        Ok(placements)
    }
}
