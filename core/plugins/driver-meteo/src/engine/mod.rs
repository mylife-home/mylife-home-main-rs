//! What the plugins stand on: the latest report each key holds, and the
//! readers following it.

pub mod stores;

mod reader;
mod store;

pub use reader::Reader;
pub use store::Store;
