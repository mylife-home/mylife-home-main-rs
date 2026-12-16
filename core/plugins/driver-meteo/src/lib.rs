//! The weather at the house, from open-meteo.
//!
//! A `source` component fetches the forecast for its coordinates and shares
//! it under a key. The `water-balance`, `current` and `forecast` components
//! name that key and read each report as it comes, whichever starts first.
//! `ui-state-weather` carries the kind of weather to the UI, as
//! `logic-clim.ui-state-mode` does for its modes.

mod engine;
mod open_meteo;

mod current;
mod forecast;
mod source;
mod ui_state_weather;
mod water_balance;
