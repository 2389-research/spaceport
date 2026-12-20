// ABOUTME: Keep one record per Rex device, and the one a window shows in front.
// ABOUTME: Hold no window, executor or lock, so a caller without GPUI holds the same fleet.
use crate::{device::DeviceKey, session::Session};

/// What a record the registry holds must answer for: its connection record and
/// the device that names it.
pub trait HasSession {
    /// This record's connection state.
    fn session(&self) -> &Session;
    /// The same record, to open or end its connection.
    fn session_mut(&mut self) -> &mut Session;
    /// The saved target this view shows, or none for a view bound to no device,
    /// such as a shared window waiting for a destination.
    fn device(&self) -> Option<&DeviceKey>;
}

/// Every Rex device this run holds, and the one a view shows in front. One
/// record per device: a second attempt at the same address replaces the record
/// it finds. Nothing here holds a window, an executor or a lock, so a reader
/// without a window holds the same fleet.
pub struct Registry<V: HasSession> {
    /// The index of the record in front, if the fleet holds one.
    current: Option<usize>,
    entries: Vec<V>,
}

impl<V: HasSession> Default for Registry<V> {
    fn default() -> Self {
        Self {
            current: None,
            entries: Vec::new(),
        }
    }
}

impl<V: HasSession> Registry<V> {
    /// Every record this fleet holds, in the order they first joined it.
    pub fn all(&self) -> &[V] {
        &self.entries
    }

    /// The record in front, when the fleet holds one.
    pub fn current(&self) -> Option<&V> {
        self.current.and_then(|index| self.entries.get(index))
    }

    /// The record in front, to change the view it holds.
    pub fn current_mut(&mut self) -> Option<&mut V> {
        self.current.and_then(|index| self.entries.get_mut(index))
    }

    /// The record for `target`, which is `None` for a view bound to no device.
    pub fn find(&self, target: Option<&str>) -> Option<&V> {
        self.find_index(target)
            .and_then(|index| self.entries.get(index))
    }

    /// The record for `target`, to open or end its connection.
    pub fn find_mut(&mut self, target: Option<&str>) -> Option<&mut V> {
        self.find_index(target)
            .and_then(|index| self.entries.get_mut(index))
    }

    /// The index of the record for `target`. A device is found by the address
    /// its view shows, never by a label or a generation.
    fn find_index(&self, target: Option<&str>) -> Option<usize> {
        self.entries
            .iter()
            .position(|view| view.device().map(DeviceKey::as_str) == target)
    }

    /// Adds `view` as the record for its device, replacing one that already
    /// stands for it in place. The first record a fleet holds is the one in
    /// front; a later device joins behind the one a window already shows.
    ///
    /// A view bound to no device is keyed as the `None` address, so a second
    /// such view replaces the first and `find(None)` answers with it.
    pub fn insert(&mut self, view: V) {
        if let Some(index) = self.find_index(view.device().map(DeviceKey::as_str)) {
            self.entries[index] = view;
            return;
        }
        self.entries.push(view);
        if self.current.is_none() {
            self.current = Some(self.entries.len() - 1);
        }
    }

    /// Takes the record for `target` out of the fleet. The device is gone:
    /// nothing re-inserts a record for it. When the record in front leaves, the
    /// last one left stands in front of the window.
    pub fn remove(&mut self, target: Option<&str>) -> Option<V> {
        let index = self.find_index(target)?;
        let removed = self.entries.remove(index);
        self.current = match self.current {
            Some(_) if self.entries.is_empty() => None,
            Some(current) if current == index => Some(self.entries.len() - 1),
            Some(current) if current > index => Some(current - 1),
            other => other,
        };
        Some(removed)
    }

    /// Brings the record for `target` in front, and says whether one stands
    /// for it. The record that was in front keeps its place in the fleet.
    pub fn foreground(&mut self, target: Option<&str>) -> bool {
        match self.find_index(target) {
            Some(index) => {
                self.current = Some(index);
                true
            }
            None => false,
        }
    }

    /// Keeps only the records `keep` accepts. The record in front stays in
    /// front while it is kept; otherwise the last record left stands in front.
    pub fn retain(&mut self, mut keep: impl FnMut(&V) -> bool) {
        let entries = std::mem::take(&mut self.entries);
        let mut kept = Vec::with_capacity(entries.len());
        let mut current = None;
        for (index, view) in entries.into_iter().enumerate() {
            if keep(&view) {
                if self.current == Some(index) {
                    current = Some(kept.len());
                }
                kept.push(view);
            }
        }
        if current.is_none() && !kept.is_empty() {
            current = Some(kept.len() - 1);
        }
        self.entries = kept;
        self.current = current;
    }
}

#[cfg(test)]
mod tests;
