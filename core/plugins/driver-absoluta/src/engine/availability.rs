//! Asking the vendor's cloud whether the panel is already busy.
//!
//! A panel takes one client at a time, so dialling while the vendor's phone
//! app holds it achieves nothing. The cloud knows, and answering this costs
//! one small request per attempt.

use std::time::Duration;

use serde::Deserialize;

/// Where the vendor reports what one panel is doing.
const ENDPOINT: &str = "https://mobile.absoluta.info/admin-api/device/status";

/// Long enough for a round trip, short enough not to hold up a retry.
const TIMEOUT: Duration = Duration::from_secs(10);

/// What the cloud says about a panel. It reports more than this; these are
/// the fields worth acting on.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    /// Whether the panel is reachable at all.
    present: bool,

    /// Whether someone else already holds it.
    busy: bool,
}

/// Whether it is worth trying to connect to this panel.
///
/// Fails open. The driver's job is to talk to a panel on the local network,
/// and a cloud service being unreachable, slow or changed is not a reason to
/// stop trying. Only a clear "someone else has it" holds the attempt back.
pub async fn is_free(uid: &str) -> bool {
    let Some(report) = fetch(uid).await else {
        return true;
    };

    if report.busy {
        tracing::debug!(
            present = report.present,
            "the panel is busy with someone else"
        );
    }

    !report.busy
}

async fn fetch(uid: &str) -> Option<Report> {
    let client = reqwest::Client::builder().timeout(TIMEOUT).build().ok()?;

    let response = match client.get(ENDPOINT).query(&[("id", uid)]).send().await {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, "could not reach the vendor's cloud");
            return None;
        }
    };

    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "the vendor's cloud refused");
        return None;
    }

    match response.json().await {
        Ok(report) => Some(report),
        Err(error) => {
            tracing::warn!(%error, "could not read what the vendor's cloud said");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_report_naming_its_fields_as_the_cloud_does() {
        let report: Report = serde_json::from_str(
            r#"{"present":true,"busy":true,"appStatus":1,"bossStatus":2,"clientsWithNotif":0}"#,
        )
        .unwrap();

        assert!(report.present);
        assert!(report.busy);
    }

    #[test]
    fn reads_a_report_of_a_panel_nobody_is_using() {
        let report: Report = serde_json::from_str(r#"{"present":true,"busy":false}"#).unwrap();

        assert!(!report.busy);
    }

    #[test]
    fn reads_a_report_that_carries_more_than_it_needs() {
        // The cloud sends fields this does not act on, and adding more must
        // not stop it being read.
        let report: Report =
            serde_json::from_str(r#"{"present":false,"busy":false,"somethingNew":{"a":1}}"#)
                .unwrap();

        assert!(!report.present);
    }
}
