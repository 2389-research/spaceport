// ABOUTME: ID-04's local request generation, and the answers a newer window discards.
// ABOUTME: Only a focus or owner change advances it; a redraw and an absent corner do not.

//! `A → B → C` advances a local generation at every change, so an answer that
//! comes back for an owner the window has left is dropped rather than shown: a
//! details lookup, an art completion, a press whose release arrives late, and
//! any surface whose owner or connection no longer matches (ID-04).
//!
//! The generation is local and visual only. It fences asynchronous work and
//! never enters an owner key, so reconnecting to the same proven owner keeps its
//! mark (ID-01). It advances on a focus or owner change and on nothing else: a
//! metadata-only redraw of a proven owner, a reconnect to the same owner and a
//! corner that shows nothing keep the generation they have, so a terminal redraw
//! cannot flash `Switching…` and an absent corner requests no artwork at all.
//!
//! The connection is the second fence and the reason [`Current`] carries a
//! boot: a generation pressed forward by a focus change alone would let a lost
//! connection's late art through, since a reconnect to the same owner does not
//! advance the generation.

use super::allocator::Owner;

/// The local request generation a window advances (ID-04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Generation(u64);

impl Generation {
    /// The generation a window is on before it points at anything.
    pub(crate) const START: Self = Self(0);

    /// The next generation: what a focus or owner change takes.
    pub(crate) fn advance(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// The count itself, for a test or a log.
    pub(crate) fn get(self) -> u64 {
        self.0
    }
}

/// A request and what it was issued for: the details behind a label, the art
/// behind a slot, or a press whose release comes later (ID-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Issued {
    /// The boot the request was issued under, so a lost connection's answer
    /// never reaches the corner.
    pub(crate) boot_id: String,
    /// The generation the window was on.
    pub(crate) generation: Generation,
    /// The owner the request was made for.
    pub(crate) owner: Owner,
}

impl Issued {
    /// The request for `owner` that the window's `generation` makes on
    /// `boot_id`.
    pub(crate) fn new(boot_id: &str, generation: Generation, owner: &Owner) -> Self {
        Self {
            boot_id: boot_id.to_owned(),
            generation,
            owner: owner.clone(),
        }
    }

    /// Whether this answer is discarded (ID-04): the window has another
    /// generation, another owner, or another connection than the one the
    /// request was issued on.
    pub(crate) fn is_discarded(&self, current: &Current<'_>) -> bool {
        self.generation != current.generation
            || current.owner != Some(&self.owner)
            || current.boot_id != Some(self.boot_id.as_str())
    }
}

/// What the window is on now, which every late answer is judged against.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Current<'a> {
    /// The boot the window's connection is on now, when it reports one.
    pub(crate) boot_id: Option<&'a str>,
    /// The generation the window is on now.
    pub(crate) generation: Generation,
    /// The owner the window is focused on now.
    pub(crate) owner: Option<&'a Owner>,
}

/// One window's requests: the owner it asked about and the generation it has
/// reached.
#[derive(Debug, Default)]
pub(crate) struct Requests {
    /// The owner the window last asked about.
    asked: Option<Owner>,
    /// The generation the window is on.
    generation: Generation,
}

impl Requests {
    /// A window that has asked about nothing yet.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The generation the window is on.
    pub(crate) fn generation(&self) -> Generation {
        self.generation
    }

    /// Notes the owner the window points at now, on `boot_id`, and answers the
    /// request that change makes: `Some` only where an eligible owner changed,
    /// which is when the label's details and its art are requested (ID-04). A
    /// corner with no eligible owner and a redraw of the owner already asked
    /// about request nothing and advance no generation.
    pub(crate) fn focus(&mut self, boot_id: &str, owner: Option<&Owner>) -> Option<Issued> {
        let Some(owner) = owner else {
            self.asked = None;
            return None;
        };
        if self.asked.as_ref() == Some(owner) {
            return None;
        }
        self.generation = self.generation.advance();
        self.asked = Some(owner.clone());
        Some(Issued::new(boot_id, self.generation, owner))
    }
}
