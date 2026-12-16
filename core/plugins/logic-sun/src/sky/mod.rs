//! The sun's movements as the components need them.

mod horizon;
mod place;
mod search;
mod timing;

pub use horizon::{Horizon, Occurrence, UnknownEvent, UnknownHorizon};
pub use place::{BadPlace, Place};
pub use search::{Reading, next_firing, read};
pub use timing::{BadTiming, Timing};
