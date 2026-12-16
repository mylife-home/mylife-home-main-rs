//! Waiting on the wall clock.

use std::time::Duration;

use chrono::{DateTime, Utc};

/// The longest a wait goes without reading the clock again.
const STEP: Duration = Duration::from_secs(60);

/// Returns once the wall clock reads `target` or later.
///
/// Sleeps in bounded steps and reads the clock between them rather than
/// sleeping the whole distance at once. A Pi takes its time from the network
/// after boot, and a single sleep sized from the time before that would wake
/// at the wrong moment: weeks out, for a daylight component in June.
pub async fn until(target: DateTime<Utc>) {
    while let Ok(left) = (target - Utc::now()).to_std() {
        if left.is_zero() {
            break;
        }

        tokio::time::sleep(left.min(STEP)).await;
    }
}
