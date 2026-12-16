//! What the plugins stand on: where each key stands, and waiting on the
//! wall clock.

pub mod clock;
pub mod stores;

mod store;

pub use store::{Store, Subscription};
