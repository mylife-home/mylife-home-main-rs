use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, WakeHandle};
use thiserror::Error;

use crate::engine::{Store, stores};
use crate::sky::{BadPlace, Place};

#[derive(Debug, Error)]
pub enum BadLocation {
    #[error(transparent)]
    Place(#[from] BadPlace),

    #[error("another location already holds the key '{0}'")]
    Taken(String),
}

/// Where the sun is reckoned from, for every component naming its key.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Coordonnées d'un lieu, partagées par clé avec les composants qui suivent le soleil",
    usage = "logic"
)]
pub struct Location {
    #[mylife_config(description = "Clé de partage avec les composants event et daylight")]
    key: String,

    #[mylife_config(description = "Latitude en degrés, positive au nord")]
    latitude: f64,

    #[mylife_config(description = "Longitude en degrés, positive à l'est")]
    longitude: f64,

    store: Option<Arc<Store>>,
}

impl MylifePluginHooks for Location {
    type Error = BadLocation;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            store: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let place = Place::new(self.latitude, self.longitude)?;
        let store = stores::acquire(&self.key);

        if !store.claim(place) {
            drop(store);
            stores::release(&self.key);

            return Err(BadLocation::Taken(self.key.clone()));
        }

        self.store = Some(store);

        Ok(())
    }
}

#[mylife_actions]
impl Location {}

impl Drop for Location {
    fn drop(&mut self) {
        let Some(store) = self.store.take() else {
            return;
        };

        store.vacate();

        drop(store);
        stores::release(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;

    use crate::engine::stores::{self, tests::is_held};

    const PLUGIN: &str = "logic-sun.location";

    #[tokio::test]
    async fn it_holds_its_place_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("key", "sun-location-held")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .start()
            .await;

        let store = stores::acquire("sun-location-held");
        assert!(store.place().is_some());

        component.terminate().await;
        assert!(store.place().is_none());

        drop(store);
        stores::release("sun-location-held");
        env.terminate().await;

        assert!(!is_held("sun-location-held"));
    }

    #[tokio::test]
    async fn it_refuses_a_point_off_the_globe() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "sun-location-bad")
            .config("latitude", 148.86)
            .config("longitude", 2.35)
            .try_start()
            .await
            .expect_err("a latitude off the globe must not start")
            .to_string();

        assert!(
            error.contains("latitude 148.86 is not between -90 and 90"),
            "{error}"
        );
        assert!(!is_held("sun-location-bad"));

        env.terminate().await;
    }

    #[tokio::test]
    async fn a_key_holds_one_location() {
        let env = TestEnv::new().await;

        let first = env
            .component(PLUGIN)
            .config("key", "sun-location-shared")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .start()
            .await;

        let error = env
            .component(PLUGIN)
            .config("key", "sun-location-shared")
            .config("latitude", 45.0)
            .config("longitude", 5.0)
            .try_start()
            .await
            .expect_err("a second location on one key must not start")
            .to_string();

        assert!(
            error.contains("another location already holds the key 'sun-location-shared'"),
            "{error}"
        );

        first.terminate().await;
        env.terminate().await;

        assert!(!is_held("sun-location-shared"));
    }
}
