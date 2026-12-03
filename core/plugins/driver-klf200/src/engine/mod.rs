//! What a box's components share: the connection to a gateway, the devices it
//! reports and where they are.

pub mod stores;

mod device;
mod runner;
mod store;

pub use device::Device;
pub use runner::start;
pub use store::{Command, Store, Subscription};
