use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use thiserror::Error;

use crate::engine::{Store, Subscription, stores};
use crate::itv2::ZoneFlag;

#[derive(Debug, Error)]
#[error(
    "'{0}' is not a zone status; expected open, tamper, fault, lowBattery, delinquency, alarm, alarm-in-memory or by-passed"
)]
pub struct UnknownStatus(String);

/// One flag of one partition's state.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Fournit la valeur d'un indicateur composant l'état d'une zone",
    usage = "sensor"
)]
pub struct ZoneStatus {
    #[mylife_config(description = "Clé de partage avec la connexion")]
    key: String,

    #[mylife_config(description = "Label de la zone")]
    label: String,

    #[mylife_config(
        description = "Nom de l'indicateur de status. Valeurs possibles: open, tamper, fault, lowBattery, delinquency, alarm, alarm-in-memory, by-passed"
    )]
    status: String,

    #[mylife_state(description = "current value")]
    value: State<bool>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
    flag: Option<ZoneFlag>,
}

impl MylifePluginHooks for ZoneStatus {
    type Error = UnknownStatus;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            label: String::new(),
            status: String::new(),
            value: State::default(),
            waker,
            store: None,
            subscription: None,
            flag: None,
        }
    }

    /// Refuses a status this does not know.
    ///
    /// Reporting false for a misspelled status would look exactly like a
    /// quiet alarm, so it is better not to start.
    fn init(&mut self) -> Result<(), Self::Error> {
        self.flag =
            Some(ZoneFlag::parse(&self.status).ok_or_else(|| UnknownStatus(self.status.clone()))?);

        let store = stores::acquire(&self.key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));

        self.store = Some(store);

        Ok(())
    }

    fn async_handler(&mut self) {
        let (Some(store), Some(flag)) = (self.store.as_ref(), self.flag) else {
            return;
        };

        let value = store.zone_flag(&self.label, flag);

        if *self.value.get() != value {
            self.value.set(value);
        }
    }
}

#[mylife_actions]
impl ZoneStatus {}

impl Drop for ZoneStatus {
    fn drop(&mut self) {
        let Some(store) = self.store.take() else {
            return;
        };

        if let Some(subscription) = self.subscription.take() {
            store.unsubscribe(subscription);
        }

        drop(store);
        stores::release(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "driver-absoluta.zone-status";

    #[tokio::test]
    async fn it_holds_its_store_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("key", "absoluta-zone-held")
            .config("label", "Cuisine")
            .config("status", "open")
            .start()
            .await;

        assert!(is_held("absoluta-zone-held"));

        component.terminate().await;
        env.terminate().await;

        assert!(!is_held("absoluta-zone-held"));
    }

    #[tokio::test]
    async fn it_reports_nothing_set_before_the_panel_says_anything() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("key", "absoluta-zone-quiet")
            .config("label", "Cuisine")
            .config("status", "open")
            .start()
            .await;

        assert_eq!(component.state("value").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_refuses_a_status_that_does_not_exist() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "absoluta-zone-bad")
            .config("label", "Cuisine")
            .config("status", "opne")
            .try_start()
            .await
            .expect_err("a status that does not exist must not start")
            .to_string();

        assert!(error.contains("'opne' is not a zone status"), "{error}");

        env.terminate().await;
    }
}
