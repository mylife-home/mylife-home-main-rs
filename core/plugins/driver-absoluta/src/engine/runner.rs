//! The task behind a connection component: it owns the link to the panel and
//! keeps the store up to date.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, oneshot};
use tokio::task::JoinHandle;
use tokio::time::{self, MissedTickBehavior};

use crate::itv2::{Client, ClientError, Command, Gate, Status};

use super::store::Store;

/// How often the panel is asked where everything stands.
///
/// An alarm's state is worth knowing promptly, and the connection keeps
/// itself alive on its own, so this rate answers only to how fresh the
/// states should be.
const REFRESH: Duration = Duration::from_secs(3);

/// How many labels one request asks for.
///
/// The panel answers a whole run at once, so a sweep of forty-odd zones
/// costs a handful of requests rather than one each. Sixteen keeps a single
/// answer well inside one packet.
const LABELS_PER_REQUEST: usize = 16;

/// How long a sweep that left something unread is left alone.
const SWEEP_RETRY: Duration = Duration::from_secs(60);

/// How many sweeps one connection makes before leaving the rest to the next
/// one.
///
/// A sweep the panel cut short says nothing about what it would have
/// answered, so it is worth starting again. One that keeps being cut short
/// is a panel that will not say, and asking all day would only fill the log.
const SWEEPS_PER_CONNECTION: usize = 3;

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

    let panel = Panel {
        store,
        client: Arc::new(Client::start(address, access_code, Some(gate))),
        zones: None,
        labels: None,
        swept: None,
        sweeps: 0,
    };

    tokio::spawn(panel.run(stopped));

    Runner { _stop: stop }
}

/// The panel as the task knows it: the link to it, what it says it has, and
/// how far the reading of its labels has got.
struct Panel {
    store: Arc<Store>,
    client: Arc<Client>,

    /// How many zones the panel says it has, which is what to ask about.
    zones: Option<usize>,

    /// The label reader, while there is one.
    labels: Option<JoinHandle<()>>,

    /// When the last sweep ended, and how many this connection has made.
    swept: Option<Instant>,
    sweeps: usize,
}

impl Panel {
    async fn run(mut self, stop: oneshot::Receiver<()>) {
        let mut status = self.client.status();
        let mut notifications = self.client.notifications();

        let mut refresh = time::interval(REFRESH);
        refresh.set_missed_tick_behavior(MissedTickBehavior::Delay);
        refresh.tick().await;

        tokio::pin!(stop);

        loop {
            tokio::select! {
                _ = &mut stop => break,

                changed = status.changed() => {
                    if changed.is_err() {
                        break;
                    }

                    let status = *status.borrow();

                    self.settle(status);
                }

                received = notifications.recv() => match received {
                    Ok(message) => self.observe(message),

                    Err(broadcast::error::RecvError::Lagged(count)) => {
                        tracing::warn!(count, "fell behind the panel");
                    }

                    Err(broadcast::error::RecvError::Closed) => break,
                },

                _ = refresh.tick() => self.tick().await,
            }
        }

        self.store.disconnect();

        if let Some(reader) = self.labels.take() {
            reader.abort();
        }

        // A label fetch may still hold a reference, in which case the session
        // closes on drop rather than being closed politely.
        if let Some(client) = Arc::into_inner(self.client) {
            client.shutdown().await;
        }
    }

    /// Takes in the connection coming or going.
    fn settle(&mut self, status: Status) {
        match status {
            Status::Open => self.store.set_connected(true),

            // Where everything stood came from the session that just went.
            // What things are called did not.
            Status::Closed | Status::Opening => {
                self.zones = None;
                self.swept = None;
                self.sweeps = 0;

                // The label reader belonged to that session too: its
                // requests would only fail now, and a failure against a
                // dead session is worth nothing to the next one.
                if let Some(reader) = self.labels.take() {
                    reader.abort();
                }

                self.store.disconnect();
            }
        }
    }

    /// Takes in what the panel said without being asked.
    fn observe(&mut self, message: Command) {
        match message {
            Command::SystemCapabilities(capabilities) => {
                tracing::debug!(
                    zones = capabilities.zones,
                    partitions = capabilities.partitions,
                    "the panel reported what it has"
                );

                self.zones = Some(capabilities.zones as usize);
            }

            Command::PartitionAssignment(assignment) => {
                tracing::debug!(
                    partitions = ?assignment.partitions,
                    "the panel said which partitions it has"
                );

                self.store.set_partitions(&assignment.partitions);
                self.fetch_labels();
            }

            Command::ZoneAssignment(assignment) => {
                tracing::debug!(
                    partition = assignment.partition,
                    zones = ?assignment.zones,
                    "the panel said which zones a partition has"
                );

                self.store.set_zones(&assignment.zones);
                self.fetch_labels();
            }

            _ => {}
        }
    }

    /// What the clock drives: picking a sweep back up, and asking where
    /// everything stands.
    async fn tick(&mut self) {
        // Nothing to ask without a session. Where things stood went with
        // the last one, and the next one says so itself.
        if !self.store.connected() {
            return;
        }

        // A status cannot be attributed to anything until its label has
        // been read, and the reader and this share the panel's one command
        // slot. Waiting gets the sensors their first real value sooner.
        if self.reading_labels() {
            return;
        }

        if self.sweep_is_due() {
            self.fetch_labels();
            return;
        }

        self.refresh_statuses().await;
    }

    /// Whether the label reader is still at it, noting the moment it is not.
    fn reading_labels(&mut self) -> bool {
        let Some(reader) = &self.labels else {
            return false;
        };

        if !reader.is_finished() {
            return true;
        }

        self.labels = None;
        self.swept = Some(Instant::now());

        false
    }

    /// Whether a sweep that left something unread is worth starting again.
    ///
    /// A label the panel has no name for comes back blank, which counts as
    /// read, so what is still missing afterwards is what the panel would
    /// not answer. That is worth another go on this connection, because
    /// nothing else will ask until the next one.
    fn sweep_is_due(&self) -> bool {
        if self.sweeps >= SWEEPS_PER_CONNECTION {
            return false;
        }

        if self.swept.is_none_or(|swept| swept.elapsed() < SWEEP_RETRY) {
            return false;
        }

        !self.store.partitions_without_label().is_empty()
            || !self.store.zones_without_label().is_empty()
    }

    /// Starts reading the labels of everything that does not have one yet.
    ///
    /// Away from the loop because a sweep is several requests and the panel
    /// answers one at a time, which would otherwise hold up everything else.
    ///
    /// The partitions and the zones are assigned in two messages a few
    /// milliseconds apart, so a reader started on the first would miss the
    /// second. It goes round again instead of a second one being started
    /// alongside it, which would ask the panel for every label twice.
    fn fetch_labels(&mut self) {
        if self
            .labels
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
        {
            return;
        }

        let labels = Labels {
            store: self.store.clone(),
            client: self.client.clone(),
        };

        self.sweeps += 1;
        self.swept = None;
        self.labels = Some(tokio::spawn(labels.sweep()));
    }

    /// Asks where every partition and zone stands.
    async fn refresh_statuses(&self) {
        let partitions = self.store.partition_numbers();

        if !partitions.is_empty() {
            match self.client.partition_status(&partitions).await {
                Ok(status) => {
                    let mut read = 0;

                    for (partition, word) in status.by_partition() {
                        self.store.set_partition_status(partition, word.clone());
                        read += 1;
                    }

                    // Asked and read apart, because a panel answering for
                    // fewer than were asked about is the quiet kind of wrong.
                    tracing::debug!(
                        asked = partitions.len(),
                        read,
                        "read the partition statuses"
                    );
                }
                Err(error) => tracing::warn!(%error, "could not read the partition statuses"),
            }
        }

        let Some(count) = self.zones.filter(|count| *count > 0) else {
            return;
        };

        match self.client.zone_status(1, count).await {
            Ok(status) => {
                let mut read = 0;

                for (zone, word) in status.by_zone() {
                    self.store.set_zone_status(zone, word.clone());
                    read += 1;
                }

                tracing::debug!(asked = count, read, "read the zone statuses");
            }
            Err(error) => tracing::warn!(%error, "could not read the zone statuses"),
        }
    }
}

/// Reading what the panel calls its partitions and zones.
///
/// A type of its own because it runs as a task of its own, away from the
/// loop, and every step of it works on the same two things.
struct Labels {
    store: Arc<Store>,
    client: Arc<Client>,
}

impl Labels {
    /// Reads a run at a time until nothing is left to have, or the panel
    /// stops answering.
    async fn sweep(self) {
        // What a pass reads stops being missing, so the next one takes the
        // run after it.
        while self.pass().await {}

        // Nothing else says the sweep is over, and what the panel would not
        // name is worth seeing.
        tracing::debug!(
            partitions = self.store.partitions_without_label().len(),
            zones = self.store.zones_without_label().len(),
            "finished reading labels"
        );
    }

    /// One pass over what is still missing a label, one request per run.
    ///
    /// Says whether anything was read, which is whether another pass is
    /// worth making. A pass that reads nothing is the end of the sweep,
    /// whether the panel had nothing left to give or would not answer.
    async fn pass(&self) -> bool {
        let partitions = span(&self.store.partitions_without_label());
        let zones = span(&self.store.zones_without_label());

        let mut read = false;

        if let Some((from, to)) = partitions {
            match self.client.partition_labels(from, to).await {
                Ok(labels) => {
                    tracing::debug!(from, to, labels = %named(&labels), "read the partition labels");

                    // Only a label the store took counts. An answer about
                    // numbers it does not hold would otherwise send the
                    // sweep round for ever over the same run.
                    for (partition, label) in labels {
                        read |= self.store.set_partition_label(partition, label);
                    }
                }

                Err(ClientError::Disconnected) => return false,

                Err(error) => {
                    tracing::warn!(%error, from, to, "could not read the partition labels");

                    return false;
                }
            }
        }

        if let Some((from, to)) = zones {
            match self.client.zone_labels(from, to).await {
                Ok(labels) => {
                    tracing::debug!(from, to, labels = %named(&labels), "read the zone labels");

                    for (zone, label) in labels {
                        read |= self.store.set_zone_label(zone, label);
                    }
                }

                Err(ClientError::Disconnected) => return false,

                Err(error) => {
                    tracing::warn!(%error, from, to, "could not read the zone labels");

                    return false;
                }
            }
        }

        read
    }
}

/// What the panel called each of them, for the log.
fn named(labels: &[(usize, String)]) -> String {
    labels
        .iter()
        .map(|(number, label)| format!("{number}={label:?}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The run worth asking about, if there is one.
///
/// Consecutive only. The panel refuses a run reaching over a number it has
/// not got, and it hands out its zones in blocks with gaps between them, so
/// a run stops at the first gap rather than spanning it.
fn span(numbers: &[usize]) -> Option<(usize, usize)> {
    let mut wanted = numbers.iter().copied();
    let first = wanted.next()?;
    let mut last = first;

    for number in wanted {
        if number != last + 1 || number - first + 1 > LABELS_PER_REQUEST {
            break;
        }

        last = number;
    }

    Some((first, last))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_about_everything_missing_in_one_run() {
        assert_eq!(span(&[1, 2, 3]), Some((1, 3)));
    }

    #[test]
    fn asks_about_nothing_when_nothing_is_missing() {
        assert_eq!(span(&[]), None);
    }

    #[test]
    fn stops_at_a_gap_rather_than_asking_about_what_the_panel_has_not_got() {
        assert_eq!(span(&[5, 6, 8]), Some((5, 6)));
    }

    #[test]
    fn breaks_a_long_run_into_requests_the_panel_will_answer() {
        let numbers: Vec<usize> = (1..=42).collect();

        assert_eq!(span(&numbers), Some((1, LABELS_PER_REQUEST)));
    }

    #[test]
    fn walks_a_real_zone_assignment_in_runs() {
        let mut missing = vec![1, 3, 9, 10, 11, 12, 13, 15, 16, 17, 18, 21, 22, 24, 25];
        let mut runs = Vec::new();

        // What a run reads has a label afterwards, which is what moves the
        // sweep on to the next run.
        while let Some((from, to)) = span(&missing) {
            runs.push((from, to));
            missing.retain(|number| !(from..=to).contains(number));
        }

        assert_eq!(
            runs,
            vec![(1, 1), (3, 3), (9, 13), (15, 18), (21, 22), (24, 25)]
        );
    }
}
