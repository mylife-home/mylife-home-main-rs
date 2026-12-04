//! The task behind a connection component: it owns the link to the panel and
//! keeps the store up to date.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, oneshot};
use tokio::task::JoinHandle;
use tokio::time::{self, MissedTickBehavior};

use crate::itv2::{Client, Command, Gate, Status};

use super::store::Store;

/// How often the panel is asked where everything stands.
///
/// An alarm's state is worth knowing promptly, and the connection keeps
/// itself alive on its own, so this rate answers only to how fresh the
/// states should be.
const REFRESH: Duration = Duration::from_secs(3);

/// Holds the task open. Dropping it stops the task and closes the session.
#[derive(Debug)]
pub struct Runner {
    _stop: oneshot::Sender<()>,
}

/// Starts the task.
///
/// `uid` identifies the panel to the vendor's cloud, which is asked before
/// each attempt whether anyone else already holds it.
pub fn start(store: Arc<Store>, address: String, access_code: String, uid: String) -> Runner {
    let (stop, stopped) = oneshot::channel();

    let gate: Gate = Arc::new(move || {
        let uid = uid.clone();

        Box::pin(async move { super::availability::is_free(&uid).await })
    });

    tokio::spawn(run(store, address, access_code, gate, stopped));

    Runner { _stop: stop }
}

async fn run(
    store: Arc<Store>,
    address: String,
    access_code: String,
    gate: Gate,
    stop: oneshot::Receiver<()>,
) {
    let client = Arc::new(Client::start(address, access_code, Some(gate)));
    let mut status = client.status();
    let mut notifications = client.notifications();

    let mut refresh = time::interval(REFRESH);
    refresh.set_missed_tick_behavior(MissedTickBehavior::Delay);
    refresh.tick().await;

    // How many zones the panel says it has, which is what to ask about.
    let mut zones = None;

    // The label reader, while one is running.
    let mut labels: Option<JoinHandle<()>> = None;

    tokio::pin!(stop);

    loop {
        tokio::select! {
            _ = &mut stop => break,

            changed = status.changed() => {
                if changed.is_err() {
                    break;
                }

                match *status.borrow() {
                    Status::Open => store.set_connected(true),
                    // Everything known came from the session that just went.
                    Status::Closed | Status::Opening => {
                        zones = None;

                        // The label reader belonged to that session too: its
                        // requests would only fail now, and what it has not
                        // read is about to be forgotten anyway.
                        if let Some(reader) = labels.take() {
                            reader.abort();
                        }

                        store.clear();
                    }
                }
            }

            received = notifications.recv() => match received {
                Ok(message) => observe(&store, &client, message, &mut zones, &mut labels),

                Err(broadcast::error::RecvError::Lagged(count)) => {
                    tracing::warn!(count, "fell behind the panel");
                }

                Err(broadcast::error::RecvError::Closed) => break,
            },

            _ = refresh.tick() => {
                // A status cannot be attributed to anything until its label
                // has been read, and the reader and this share the panel's
                // one command slot. Waiting gets the sensors their first
                // real value sooner.
                if labels.as_ref().is_some_and(|reader| !reader.is_finished()) {
                    continue;
                }

                refresh_statuses(&client, &store, zones).await;
            }
        }
    }

    store.clear();

    // A label fetch may still hold a reference, in which case the session
    // closes on drop rather than being closed politely.
    if let Some(client) = Arc::into_inner(client) {
        client.shutdown().await;
    }
}

/// Takes in what the panel said without being asked.
fn observe(
    store: &Arc<Store>,
    client: &Arc<Client>,
    message: Command,
    zones: &mut Option<usize>,
    labels: &mut Option<JoinHandle<()>>,
) {
    match message {
        Command::SystemCapabilities(capabilities) => {
            tracing::debug!(
                zones = capabilities.zones,
                partitions = capabilities.partitions,
                "the panel reported what it has"
            );

            *zones = Some(capabilities.zones as usize);
        }

        Command::PartitionAssignment(assignment) => {
            store.set_partitions(&assignment.partitions);
            fetch_labels(store.clone(), client.clone(), labels);
        }

        Command::ZoneAssignment(assignment) => {
            store.set_zones(&assignment.zones);
            fetch_labels(store.clone(), client.clone(), labels);
        }

        _ => {}
    }
}

/// Reads the labels of everything that does not have one yet.
///
/// Away from the loop because it is one request per label and the panel
/// answers one at a time, which would otherwise hold up everything else.
///
/// The partitions and the zones are assigned in two messages a few
/// milliseconds apart, so a reader started on the first would miss the
/// second. It goes round again instead of a second one being started
/// alongside it, which would ask the panel for every label twice.
fn fetch_labels(store: Arc<Store>, client: Arc<Client>, running: &mut Option<JoinHandle<()>>) {
    if running.as_ref().is_some_and(|reader| !reader.is_finished()) {
        return;
    }

    *running = Some(tokio::spawn(async move {
        // A pass that reads nothing has either finished the work or cannot
        // make progress; either way there is no point going round again.
        while read_labels(&store, &client).await {}
    }));
}

/// One pass over everything still missing a label, reporting whether it read
/// any.
async fn read_labels(store: &Store, client: &Client) -> bool {
    let mut read = false;

    for partition in store.partitions_without_label() {
        match client.partition_label(partition as u32).await {
            Ok(label) => {
                store.set_partition_label(partition, label);
                read = true;
            }
            Err(error) => {
                tracing::warn!(%error, partition, "could not read a partition label");
            }
        }
    }

    for zone in store.zones_without_label() {
        match client.zone_label(zone as u32).await {
            Ok(label) => {
                store.set_zone_label(zone, label);
                read = true;
            }
            Err(error) => tracing::warn!(%error, zone, "could not read a zone label"),
        }
    }

    read
}

/// Asks where every partition and zone stands.
async fn refresh_statuses(client: &Client, store: &Store, zones: Option<usize>) {
    let partitions = store.partition_numbers();

    if !partitions.is_empty() {
        match client.partition_status(&partitions).await {
            Ok(status) => {
                for (partition, word) in status.by_partition() {
                    store.set_partition_status(partition, word.clone());
                }
            }
            Err(error) => tracing::warn!(%error, "could not read the partition statuses"),
        }
    }

    let Some(count) = zones.filter(|count| *count > 0) else {
        return;
    };

    match client.zone_status(1, count).await {
        Ok(status) => {
            for (zone, word) in status.by_zone() {
                store.set_zone_status(zone, word.clone());
            }
        }
        Err(error) => tracing::warn!(%error, "could not read the zone statuses"),
    }
}
