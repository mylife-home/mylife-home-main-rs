//! The task behind a box component: it owns the connection and keeps the
//! store up to date.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{self, MissedTickBehavior};

use crate::gateway::{Client, MainParameter, Session, SessionEvent, Status, StatusDetail};

use super::device::{Device, DeviceState, position_from_gateway, position_to_gateway};
use super::store::{Command, Store};

/// How often the device list is rebuilt, so a renamed or newly paired
/// actuator appears without waiting for a reconnection.
const REFRESH_DEVICES: Duration = Duration::from_secs(60);

/// How often positions are read back.
const REFRESH_STATES: Duration = Duration::from_secs(10);

/// How long a second connection is given to open before the gateway is taken
/// to be holding a dead one.
const SECOND_CONNECTION: Duration = Duration::from_secs(30);

/// Starts the task. It stops once the store has no way to reach it, which is
/// what [`Store::detach`] does.
pub fn start(store: Arc<Store>, address: String, password: String) {
    let (sender, commands) = mpsc::unbounded_channel();
    store.attach(sender);

    tokio::spawn(run(store, address, password, commands));
}

async fn run(
    store: Arc<Store>,
    address: String,
    password: String,
    mut commands: mpsc::UnboundedReceiver<Command>,
) {
    let client = Arc::new(Client::start(address.clone(), password.clone()));
    let mut status = client.status();

    // Intervals are held across iterations, so a tick is never lost to
    // whatever else the loop handled in the meantime.
    let mut devices = interval(REFRESH_DEVICES);
    let mut states = interval(REFRESH_STATES);

    loop {
        tokio::select! {
            command = commands.recv() => {
                let Some(command) = command else {
                    break;
                };

                execute(&client, &store, command).await;
            }

            changed = status.changed() => {
                if changed.is_err() {
                    break;
                }

                let now = *status.borrow();
                store.set_online(now == Status::Open);

                if now == Status::Open {
                    // Before anything is asked of the gateway, and not
                    // alongside it: the gateway has two sockets and little
                    // else, and opening the second while the first is waiting
                    // on a system table is enough for it to answer neither.
                    let kept = free_leaked_connection(
                        client.clone(),
                        address.clone(),
                        password.clone(),
                    )
                    .await;

                    // A gateway that is restarting has nothing to tell us;
                    // the connection will come back and this will run again.
                    if kept {
                        refresh_devices(&client, &store).await;
                        refresh_states(&client, &store).await;
                    }
                }
            }

            _ = devices.tick() => refresh_devices(&client, &store).await,

            _ = states.tick() => refresh_states(&client, &store).await,
        }
    }

    store.set_online(false);

    // A probe may still hold a reference, in which case the connection closes
    // on drop instead of being closed politely.
    if let Some(client) = Arc::into_inner(client) {
        client.shutdown().await;
    }
}

fn interval(period: Duration) -> time::Interval {
    let mut interval = time::interval(period);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

    interval
}

/// Rebuilds the device list from the system table and the node names.
async fn refresh_devices(client: &Client, store: &Store) {
    let table = match client.system_table().await {
        Ok(table) => table,
        Err(error) => {
            tracing::warn!(%error, "could not read the system table");
            return;
        }
    };

    let nodes = match client.nodes().await {
        Ok(nodes) => nodes,
        Err(error) => {
            tracing::warn!(%error, "could not read the node information");
            return;
        }
    };

    // The system table says what a node is, the node information says what it
    // is called, and a component configures the name.
    let names: HashMap<u8, String> = nodes
        .into_iter()
        .map(|node| (node.node_id, node.name))
        .collect();

    let devices = table
        .into_iter()
        .filter_map(|object| {
            let Some(name) = names.get(&object.index) else {
                tracing::warn!(index = object.index, "the gateway named no such node");
                return None;
            };

            Some(Device {
                index: object.index,
                name: name.clone(),
                address: object.actuator_address,
                actuator_type: object.actuator_type,
            })
        })
        .collect();

    store.set_devices(devices);
}

/// Reads back where every known device is.
async fn refresh_states(client: &Client, store: &Store) {
    let indexes = store.device_indexes();

    if indexes.is_empty() {
        return;
    }

    let statuses = match client.node_status(indexes).await {
        Ok(statuses) => statuses,
        Err(error) => {
            tracing::warn!(%error, "could not read the device positions");
            return;
        }
    };

    let states = statuses
        .iter()
        .filter_map(|status| {
            let StatusDetail::MainInfo { current, .. } = status.detail else {
                return None;
            };

            let position = position_from_gateway(MainParameter::from_code(current))?;

            Some(DeviceState {
                index: status.node,
                position,
            })
        })
        .collect();

    store.set_states(states);
}

async fn execute(client: &Arc<Client>, store: &Arc<Store>, command: Command) {
    let session = match command {
        Command::SetPosition { node, position } => client
            .set_position(node, position_to_gateway(position))
            .await
            .map(|session| Some((node, session))),

        // The current value freezes a movement where it is, section 13.4.
        Command::Stop { node } => client
            .set_position(node, MainParameter::Current)
            .await
            .map(|session| Some((node, session))),

        Command::Mode { node } => client
            .run_default_mode(node)
            .await
            .map(|session| Some((node, session))),

        Command::Reboot => client.reboot().await.map(|()| None),
    };

    match session {
        Ok(Some((node, session))) => {
            tokio::spawn(follow(store.clone(), node, session));
        }
        Ok(None) => {}
        Err(error) => tracing::warn!(%error, ?command, "could not carry this out"),
    }
}

/// Follows a movement, so a component can show that one is running and see
/// the position change as it goes rather than at the next poll.
async fn follow(store: Arc<Store>, node: u8, mut session: Session) {
    store.set_executing(node, true);

    while let Some(event) = session.next().await {
        match event {
            Ok(SessionEvent::RunStatus(status)) => {
                if let Some(position) =
                    position_from_gateway(MainParameter::from_code(status.value))
                {
                    store.set_state(DeviceState {
                        index: status.node,
                        position,
                    });
                }
            }
            Ok(SessionEvent::RemainingTime(_)) => {}
            Err(error) => {
                tracing::warn!(%error, node, "stopped following a movement");
                break;
            }
        }
    }

    store.set_executing(node, false);
}

/// Restarts the gateway when it will not take a second connection, reporting
/// whether the connection in hand is still worth using.
///
/// This is one of two ways the gateway gets restarted, and they cover
/// different failures. This one runs over a connection that works, and frees
/// a socket the gateway is holding for a client that is gone. The other is an
/// automation outside this driver, which cuts power at the plug when a box
/// component reports itself offline for long enough, and is the only thing
/// that reaches a gateway no connection can be made to at all.
async fn free_leaked_connection(client: Arc<Client>, address: String, password: String) -> bool {
    if second_connection_opens(address, password).await {
        return true;
    }

    tracing::warn!("the gateway will not take a second connection, restarting it");

    if let Err(error) = client.reboot().await {
        tracing::error!(%error, "could not restart the gateway");
    }

    false
}

async fn second_connection_opens(address: String, password: String) -> bool {
    let probe = Client::start(address, password);
    let mut status = probe.status();

    let opened = time::timeout(SECOND_CONNECTION, wait_open(&mut status))
        .await
        .unwrap_or(false);

    probe.shutdown().await;

    opened
}

async fn wait_open(status: &mut watch::Receiver<Status>) -> bool {
    loop {
        if *status.borrow() == Status::Open {
            return true;
        }

        if status.changed().await.is_err() {
            return false;
        }
    }
}
