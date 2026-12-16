use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Mémorise un pourcentage, avec des actions on, off et bascule autour d'un seuil",
    usage = "logic"
)]
pub struct ValuePercent {
    #[mylife_config(
        name = "toggleThreshold",
        description = "Valeur partir de laquelle toggle passe à OFF ou ON. Typiquement 1 (Note: peut être écrasé par l'action 'setToggleThreshold'"
    )]
    config_toggle_threshold: i64,

    #[mylife_config(
        name = "onValue",
        description = "Valeur définie lorsqu'on passe à ON. Typiquement 100 (Note: peut être écrasé par l'action 'setOnValue'"
    )]
    config_on_value: i64,

    #[mylife_config(
        name = "offValue",
        description = "Valeur définie lorsqu'on passe à OFF. Typiquement 0 (Note: peut être écrasé par l'action 'setOffValue'"
    )]
    config_off_value: i64,

    #[mylife_state(
        r#type = "range[0;100]",
        description = "Valeur partir de laquelle toggle passe à OFF ou ON. Typiquement 1"
    )]
    toggle_threshold: State<i64>,

    #[mylife_state(
        r#type = "range[0;100]",
        description = "Valeur définie lorsqu'on passe à ON. Typiquement 100"
    )]
    on_value: State<i64>,

    #[mylife_state(
        r#type = "range[0;100]",
        description = "Valeur définie lorsqu'on passe à OFF. Typiquement 0"
    )]
    off_value: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for ValuePercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.toggle_threshold.set(self.config_toggle_threshold);
        self.on_value.set(self.config_on_value);
        self.off_value.set(self.config_off_value);
        self.value.set(*self.off_value.get());
        Ok(())
    }
}

#[mylife_actions]
impl ValuePercent {
    #[mylife_action(r#type = "range[0;100]")]
    fn set_value(&mut self, arg: i64) {
        self.value.set(arg);
    }

    #[mylife_action(r#type = "range[-1;100]")]
    fn set_pulse(&mut self, arg: i64) {
        if arg != -1 {
            self.value.set(arg);
        }
    }

    #[mylife_action]
    fn on(&mut self, arg: bool) {
        if arg {
            self.value.set(*self.on_value.get());
        }
    }

    #[mylife_action]
    fn off(&mut self, arg: bool) {
        if arg {
            self.value.set(*self.off_value.get());
        }
    }

    #[mylife_action]
    fn toggle(&mut self, arg: bool) {
        if arg {
            if *self.value.get() < *self.toggle_threshold.get() {
                self.value.set(*self.on_value.get());
            } else {
                self.value.set(*self.off_value.get());
            }
        }
    }

    #[mylife_action(r#type = "range[0;100]")]
    fn set_toggle_threshold(&mut self, arg: i64) {
        self.toggle_threshold.set(arg);
    }

    #[mylife_action(r#type = "range[0;100]")]
    fn set_on_value(&mut self, arg: i64) {
        let need_update = *self.value.get() == *self.on_value.get();
        self.on_value.set(arg);
        if need_update {
            self.value.set(*self.on_value.get());
        }
    }

    #[mylife_action(r#type = "range[0;100]")]
    fn set_off_value(&mut self, arg: i64) {
        let need_update = *self.value.get() == *self.off_value.get();
        self.off_value.set(arg);
        if need_update {
            self.value.set(*self.off_value.get());
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.value-percent";

    async fn component(env: &TestEnv) -> core_component_host::testing::Component {
        env.component(PLUGIN)
            .config("toggleThreshold", 1)
            .config("onValue", 100)
            .config("offValue", 0)
            .start()
            .await
    }

    #[tokio::test]
    async fn it_starts_on_its_off_value_and_publishes_its_config() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        assert_eq!(component.state("value").await, Value::Range(0));
        assert_eq!(component.state("toggleThreshold").await, Value::Range(1));
        assert_eq!(component.state("onValue").await, Value::Range(100));
        assert_eq!(component.state("offValue").await, Value::Range(0));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn on_and_off_use_the_configured_values() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("on", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.action("off", Value::Bool(false));
        component.wait_state("value", Value::Range(100)).await;

        component.action("off", Value::Bool(true));
        component.wait_state("value", Value::Range(0)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn toggle_swings_around_its_threshold() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("toggle", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.action("toggle", Value::Bool(true));
        component.wait_state("value", Value::Range(0)).await;

        // Below the threshold of 1, so the next toggle counts it as off.
        component.action("setValue", Value::Range(0));
        component.action("toggle", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn set_pulse_ignores_minus_one() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("setPulse", Value::Range(40));
        component.wait_state("value", Value::Range(40)).await;

        component.action("setPulse", Value::Range(-1));
        component.wait_state("value", Value::Range(40)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn the_threshold_can_be_moved_at_runtime() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("setToggleThreshold", Value::Range(50));
        component
            .wait_state("toggleThreshold", Value::Range(50))
            .await;

        // 40 is below the new threshold, so toggle reads it as off.
        component.action("setValue", Value::Range(40));
        component.action("toggle", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn moving_the_on_value_carries_a_value_that_is_already_on() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("on", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.action("setOnValue", Value::Range(80));
        component.wait_state("value", Value::Range(80)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn moving_the_on_value_leaves_a_value_that_is_not_on() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("setValue", Value::Range(50));
        component.wait_state("value", Value::Range(50)).await;

        component.action("setOnValue", Value::Range(80));
        component.wait_state("onValue", Value::Range(80)).await;
        assert_eq!(component.state("value").await, Value::Range(50));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn moving_the_off_value_carries_a_value_that_is_already_off() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        assert_eq!(component.state("value").await, Value::Range(0));

        component.action("setOffValue", Value::Range(20));
        component.wait_state("value", Value::Range(20)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
