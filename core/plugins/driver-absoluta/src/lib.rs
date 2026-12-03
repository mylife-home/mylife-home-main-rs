//! Bentel Absoluta alarm panel driver, over the ITv2 protocol.
//!
//! `doc/` holds notes on the protocol. The reference is a decompilation of the
//! vendor's own Java client, which those notes were taken from.

mod itv2;

mod connection;
mod engine;
mod partition_status;
mod zone_status;
