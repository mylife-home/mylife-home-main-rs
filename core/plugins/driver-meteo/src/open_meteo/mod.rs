//! The open-meteo forecast API, and what its answers say about the garden.

mod client;
mod coordinates;
mod report;
mod weather;

pub use client::Client;
pub use coordinates::{BadCoordinates, Coordinates};
pub use report::{Day, Hour, Now, Report};
pub use weather::Weather;

/// How far back and ahead the hourly series reaches, which bounds the window
/// a water balance can ask for.
pub const PAST_HOURS: i64 = 168;
pub const AHEAD_HOURS: i64 = 48;

/// How many days the daily series holds, today first.
pub const DAYS: i64 = 7;

#[cfg(test)]
pub mod tests {
    pub use super::report::tests::report;
}
