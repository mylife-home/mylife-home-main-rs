//! The sun, reckoned from where the house stands.
//!
//! A `location` component holds the coordinates under a key. The `event` and
//! `daylight` components name that key and follow it, whichever starts first.
//! Positions come from `solar-positioning` through its Julian day API, which
//! keeps its own time types out of a tree built on chrono.

mod engine;
mod sky;

mod daylight;
mod event;
mod location;
