//! The ten studies, in the order the review app lists them. Each one is ported
//! into its own module beside this file and named in the table, so the engine
//! stays geometry and a study can be read beside its original.

use super::engine::G;

/// The plot of each study by index, in the review app's order: Phase Lock,
/// Xenotype, Fold Engine, Rosetta, Intercept, Flux Stack, Sideband, Hypercage,
/// Mind Map, Strata. A study still to be ported holds `None`, and the frame is
/// then the shared preamble alone.
const PLOTS: [Option<fn(&mut G)>; 10] = [
    None, // Phase Lock
    None, // Xenotype
    None, // Fold Engine
    None, // Rosetta
    None, // Intercept
    None, // Flux Stack
    None, // Sideband
    None, // Hypercage
    None, // Mind Map
    None, // Strata
];

/// Has study `index` add its figure to `g`, if it has been ported yet.
pub(super) fn plot(index: usize, g: &mut G) {
    if let Some(Some(plot)) = PLOTS.get(index) {
        plot(g);
    }
}
