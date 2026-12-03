//! Velux KLF 200 driver. `doc/` holds the vendor's API specification, which is
//! the reference this implementation follows.

pub mod gateway;

mod engine;
mod klf_box;
mod roller_shutter;
