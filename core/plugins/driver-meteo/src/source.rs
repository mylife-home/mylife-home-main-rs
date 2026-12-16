use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use thiserror::Error;
use tokio::task::JoinHandle;

use crate::engine::{Store, stores};
use crate::open_meteo::{BadCoordinates, Client, Coordinates};

/// Between two fetches. open-meteo refreshes its current conditions every
/// 15 minutes, and asks for no more than 10,000 calls a day.
const REFRESH: Duration = Duration::from_secs(15 * 60);

/// After a failed fetch, such as at boot before the network is up.
const RETRY: Duration = Duration::from_secs(60);

#[derive(Debug, Error)]
pub enum BadSource {
    #[error(transparent)]
    Coordinates(#[from] BadCoordinates),

    #[error("could not build the HTTP client: {0}")]
    Client(#[from] reqwest::Error),

    #[error("another source already holds the key '{0}'")]
    Taken(String),
}

/// Fetches the weather for a place, for every component naming its key.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Météo d'un lieu depuis open-meteo, partagée par clé avec les composants qui la lisent",
    usage = "sensor"
)]
pub struct Source {
    #[mylife_config(
        description = "Clé de partage avec les composants water-balance, current et forecast"
    )]
    key: String,

    #[mylife_config(description = "Latitude en degrés, positive au nord")]
    latitude: f64,

    #[mylife_config(description = "Longitude en degrés, positive à l'est")]
    longitude: f64,

    #[mylife_state(description = "Vrai quand la dernière lecture a réussi")]
    online: State<bool>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    reached: Arc<AtomicBool>,
    job: Option<JoinHandle<()>>,
}

impl MylifePluginHooks for Source {
    type Error = BadSource;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            online: Default::default(),
            waker,
            store: None,
            reached: Default::default(),
            job: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let coordinates = Coordinates::new(self.latitude, self.longitude)?;
        let client = Client::new()?;
        let store = stores::acquire(&self.key);

        if !store.claim() {
            drop(store);
            stores::release(&self.key);

            return Err(BadSource::Taken(self.key.clone()));
        }

        self.online.set(false);

        let notify = {
            let waker = self.waker.clone();
            move || waker.wake()
        };

        self.job = Some(tokio::spawn(run(
            client,
            coordinates,
            store.clone(),
            self.reached.clone(),
            notify,
        )));

        self.store = Some(store);

        Ok(())
    }

    fn async_handler(&mut self) {
        let reached = self.reached.load(Ordering::Relaxed);

        if *self.online.get() != reached {
            self.online.set(reached);
        }
    }
}

#[mylife_actions]
impl Source {}

impl Drop for Source {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.abort();
        }

        let Some(store) = self.store.take() else {
            return;
        };

        store.vacate();

        drop(store);
        stores::release(&self.key);
    }
}

async fn run<Notify: Fn()>(
    client: Client,
    coordinates: Coordinates,
    store: Arc<Store>,
    reached: Arc<AtomicBool>,
    notify: Notify,
) {
    loop {
        let pause = match client.fetch(coordinates).await {
            Ok(report) => {
                tracing::debug!(fetched = %report.fetched, "weather fetched");
                store.publish(Arc::new(report));
                reached.store(true, Ordering::Relaxed);
                REFRESH
            }
            Err(error) => {
                tracing::warn!(%error, "could not fetch the weather");
                store.missed();
                reached.store(false, Ordering::Relaxed);
                RETRY
            }
        };

        notify();
        tokio::time::sleep(pause).await;
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;

    use crate::engine::stores::{self, tests::is_held};

    const PLUGIN: &str = "driver-meteo.source";

    #[tokio::test]
    async fn it_refuses_a_point_off_the_globe() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "meteo-source-bad")
            .config("latitude", 48.86)
            .config("longitude", 182.35)
            .try_start()
            .await
            .expect_err("a longitude off the globe must not start")
            .to_string();

        assert!(
            error.contains("longitude 182.35 is not between -180 and 180"),
            "{error}"
        );
        assert!(!is_held("meteo-source-bad"));

        env.terminate().await;
    }

    #[tokio::test]
    async fn a_key_holds_one_source() {
        let env = TestEnv::new().await;

        // Held here rather than by a first source, which would fetch.
        let store = stores::acquire("meteo-source-shared");
        assert!(store.claim());

        let error = env
            .component(PLUGIN)
            .config("key", "meteo-source-shared")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .try_start()
            .await
            .expect_err("a second source on one key must not start")
            .to_string();

        assert!(
            error.contains("another source already holds the key 'meteo-source-shared'"),
            "{error}"
        );

        drop(store);
        stores::release("meteo-source-shared");
        env.terminate().await;

        assert!(!is_held("meteo-source-shared"));
    }
}
