//! The colour ramp the About box's mark and credits share: colours taken from a
//! short set of stops, so a palette is a value the maths returns rather than a
//! table it indexes. The five demoscene layers that used to paint under the
//! credits went with the legacy route.

pub(super) mod ramp;

#[cfg(test)]
mod tests;
