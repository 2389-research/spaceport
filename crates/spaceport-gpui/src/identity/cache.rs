// ABOUTME: MT-02's ceilings on identity artwork: 8 MiB a window, 32 MiB the process, LRU out.
// ABOUTME: The accounting only: which window holds what, what it costs, and what has to go.

//! The identity's artwork cache has two ceilings (MT-02): 8 MiB for one window
//! and 32 MiB for the process across its windows, least-recently-used out. What
//! is held is the built sign path a mark is cut from — the CPU buffer — and, for
//! a treatment that caches a raster, the GPU allocation of it; [`Cost`] states
//! both so one ceiling covers whichever a treatment spends. Callsign spends
//! nothing on the GPU today: its plate is quads and its sign is a path the
//! window bins each frame rather than a texture the cache keeps, so every entry
//! it charges is CPU alone.
//!
//! This module decides nothing about paths: [`Budget`] is the accounting, keyed
//! by whatever a caller holds, and it answers which entries have to go so its
//! caller can drop them ([`sign`](super::sign) is the one caller). A window's
//! ceiling is applied first, then the process's across windows, so one window's
//! many sizes cannot take another window's room and the window the reader left
//! gives way before the one in front of them.
//!
//! An entry past either ceiling on its own is never held: the alternative is
//! emptying the cache to hold one path that is already too big, so the caller
//! draws it uncached instead.

use std::collections::HashMap;
use std::hash::Hash;

/// The most one window's identity artwork may hold (MT-02).
pub(crate) const WINDOW_BYTES: u64 = 8 * 1024 * 1024;

/// The most the process's identity artwork may hold across its windows (MT-02).
pub(crate) const PROCESS_BYTES: u64 = 32 * 1024 * 1024;

/// The most entries one window keeps whatever they cost: 24 signs at a handful
/// of boxes and stroke widths, so a resize storm churns the cache rather than
/// growing it.
pub(crate) const ENTRIES: usize = 96;

/// What holding one entry costs, in bytes: the CPU buffer the window built and
/// the GPU allocation the renderer holds of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cost {
    /// The bytes of the buffer the window holds.
    pub(crate) cpu: u64,
    /// The bytes of the allocation the renderer holds for it.
    pub(crate) gpu: u64,
}

impl Cost {
    /// The total the ceilings are counted in.
    pub(crate) fn bytes(self) -> u64 {
        self.cpu.saturating_add(self.gpu)
    }
}

/// What one charge did: the entries to drop, and whether the new one is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Charged<K> {
    /// The entries to drop, least recently used first, each with the window
    /// holding it.
    pub(crate) dropped: Vec<(u64, K)>,
    /// Whether the caller may keep the entry it charged for. An entry past a
    /// ceiling on its own is not held.
    pub(crate) held: bool,
}

/// The identity's artwork memory: what each window holds, what it costs, and
/// which entry was used last.
#[derive(Clone, Debug)]
pub(crate) struct Budget<K> {
    /// The last use stamped, so an entry used later than another reads later.
    clock: u64,
    /// The bytes every window holds together.
    total: u64,
    /// Each window's share, keyed by the token its painter states.
    windows: HashMap<u64, Share<K>>,
}

impl<K> Default for Budget<K> {
    fn default() -> Self {
        Self {
            clock: 0,
            total: 0,
            windows: HashMap::new(),
        }
    }
}

/// One window's share of the cache.
#[derive(Clone, Debug)]
struct Share<K> {
    /// The bytes this window holds.
    bytes: u64,
    /// When this window last held or used an entry.
    used: u64,
    /// The entries it holds, and when each was last used.
    held: HashMap<K, Held>,
}

impl<K> Default for Share<K> {
    fn default() -> Self {
        Self {
            bytes: 0,
            used: 0,
            held: HashMap::new(),
        }
    }
}

/// One held entry: what it costs and when it was last used.
#[derive(Clone, Copy, Debug)]
struct Held {
    /// The bytes it is charged.
    bytes: u64,
    /// When it was last used.
    used: u64,
}

impl<K: Clone + Eq + Hash> Budget<K> {
    /// Whether `window` still holds `key`, which becomes the most recently used
    /// entry of its window and of the process either way.
    pub(crate) fn touch(&mut self, window: u64, key: &K) -> bool {
        let used = self.tick();
        let Some(share) = self.windows.get_mut(&window) else {
            return false;
        };
        let Some(held) = share.held.get_mut(key) else {
            return false;
        };
        held.used = used;
        share.used = used;
        true
    }

    /// Charges `cost` for `window` to hold `key`, answering what has to go so
    /// that both ceilings hold: this window's own oldest entries first, then the
    /// oldest of the window that has gone longest without a use.
    pub(crate) fn charge(&mut self, window: u64, key: K, cost: Cost) -> Charged<K> {
        let bytes = cost.bytes();
        if bytes > WINDOW_BYTES || bytes > PROCESS_BYTES {
            return Charged {
                dropped: Vec::new(),
                held: false,
            };
        }
        let used = self.tick();
        let mut dropped = Vec::new();
        {
            let share = self.windows.entry(window).or_default();
            share.used = used;
            if share.held.contains_key(&key) {
                return Charged {
                    dropped,
                    held: true,
                };
            }
            share.held.insert(key.clone(), Held { bytes, used });
            share.bytes = share.bytes.saturating_add(bytes);
            self.total = self.total.saturating_add(bytes);
            while share.bytes > WINDOW_BYTES || share.held.len() > ENTRIES {
                let Some(victim) = oldest(share, Some(&key)) else {
                    break;
                };
                let Some(held) = share.held.remove(&victim) else {
                    break;
                };
                share.bytes = share.bytes.saturating_sub(held.bytes);
                self.total = self.total.saturating_sub(held.bytes);
                dropped.push((window, victim));
            }
        }
        while self.total > PROCESS_BYTES {
            let Some(window) = self.oldest_window() else {
                break;
            };
            let Some(victim) = self
                .windows
                .get(&window)
                .and_then(|share| oldest(share, None))
            else {
                break;
            };
            let Some(share) = self.windows.get_mut(&window) else {
                break;
            };
            let Some(held) = share.held.remove(&victim) else {
                break;
            };
            share.bytes = share.bytes.saturating_sub(held.bytes);
            self.total = self.total.saturating_sub(held.bytes);
            dropped.push((window, victim));
        }
        Charged {
            dropped,
            held: true,
        }
    }

    /// Forgets everything `window` holds, answering the entries dropped: what
    /// a store's per-window reset needs so another window's share, and the
    /// process total, stay as they were.
    #[cfg(test)]
    pub(crate) fn forget(&mut self, window: u64) -> Vec<K> {
        let Some(share) = self.windows.remove(&window) else {
            return Vec::new();
        };
        self.total = self.total.saturating_sub(share.bytes);
        share.held.into_keys().collect()
    }

    /// The bytes every window holds together.
    #[cfg(test)]
    pub(crate) fn total(&self) -> u64 {
        self.total
    }

    /// The bytes `window` holds.
    #[cfg(test)]
    pub(crate) fn held_by(&self, window: u64) -> u64 {
        self.windows.get(&window).map_or(0, |share| share.bytes)
    }

    /// The next use stamp.
    fn tick(&mut self) -> u64 {
        self.clock = self.clock.saturating_add(1);
        self.clock
    }

    /// The window that has gone longest without a use while holding anything.
    fn oldest_window(&self) -> Option<u64> {
        self.windows
            .iter()
            .filter(|(_, share)| !share.held.is_empty())
            .min_by_key(|(_, share)| share.used)
            .map(|(window, _)| *window)
    }
}

/// The least recently used entry of `share`, never `skip`, which is the entry
/// just charged for.
fn oldest<K: Clone + Eq + Hash>(share: &Share<K>, skip: Option<&K>) -> Option<K> {
    share
        .held
        .iter()
        .filter(|(key, _)| Some(*key) != skip)
        .min_by_key(|(_, held)| held.used)
        .map(|(key, _)| key.clone())
}
