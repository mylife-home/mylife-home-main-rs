//! Hosts one plugin component: the actor that configures a plugin instance,
//! registers it and routes states and actions between it and the registry.
//!
//! It knows nothing of which plugins exist, taking the one it is to run from
//! its caller.
//!
//! The `testing` feature adds a harness that drives a component the way the
//! core does, for a plugin crate to test its own components with.

mod local_component;

#[cfg(feature = "testing")]
pub mod testing;

pub use local_component::{
    ComponentStartError, ConfigTranslationError, LocalComponentActorError, LocalComponentConfig,
    LocalComponentHandle, RawConfig,
};
