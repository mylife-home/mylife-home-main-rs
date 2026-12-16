use std::convert::Infallible;

use chrono::{DateTime, Utc};
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Date exposée à l'interface utilisateur", usage = "ui")]
pub struct UiStateDatetime {
    #[mylife_state]
    value: State<DateTime<Utc>>,
}

impl MylifePluginHooks for UiStateDatetime {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl UiStateDatetime {
    #[mylife_action]
    fn set_value(&mut self, arg: DateTime<Utc>) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "ui-base.ui-state-datetime";

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        let date = DateTime::from_timestamp_millis(1_764_000_000_000).unwrap();

        component.action("setValue", Value::Datetime(date));
        component.wait_state("value", Value::Datetime(date)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
