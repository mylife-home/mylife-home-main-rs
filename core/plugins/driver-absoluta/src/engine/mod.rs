//! What a panel's components share: the connection to it, and where its
//! partitions and zones stand.

pub mod stores;

mod availability;
mod runner;
mod store;

pub use runner::{Runner, start};
pub use store::{Store, Subscription};
