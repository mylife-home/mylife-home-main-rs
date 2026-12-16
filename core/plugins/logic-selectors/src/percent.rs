use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

/// What the state rests on, and what an unusable config slot selects.
const IDLE: i64 = -1;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Impulsion d'un pourcentage choisi parmi 10 configurés, ou décalé d'un pas par up et down",
    usage = "logic"
)]
pub struct Percent {
    #[mylife_config]
    value0: i64,

    #[mylife_config]
    value1: i64,

    #[mylife_config]
    value2: i64,

    #[mylife_config]
    value3: i64,

    #[mylife_config]
    value4: i64,

    #[mylife_config]
    value5: i64,

    #[mylife_config]
    value6: i64,

    #[mylife_config]
    value7: i64,

    #[mylife_config]
    value8: i64,

    #[mylife_config]
    value9: i64,

    #[mylife_config]
    step: i64,

    #[mylife_state(r#type = "range[-1;100]")]
    value: State<i64>,

    /// The ten configured values, so an action selects by index.
    values: [i64; 10],

    /// Where `up` and `down` count from: what the component this one drives
    /// last published, fed back through `setValue`.
    loopback: i64,
}

impl MylifePluginHooks for Percent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.values = [
            self.value0,
            self.value1,
            self.value2,
            self.value3,
            self.value4,
            self.value5,
            self.value6,
            self.value7,
            self.value8,
            self.value9,
        ]
        .map(|value| {
            if (0..=100).contains(&value) {
                value
            } else {
                IDLE
            }
        });

        self.step = self.step.clamp(1, 100);
        self.value.set(IDLE);
        Ok(())
    }
}

#[mylife_actions]
impl Percent {
    #[mylife_action(r#type = "range[0;100]")]
    fn set_value(&mut self, arg: i64) {
        self.loopback = arg;
    }

    #[mylife_action]
    fn up(&mut self, arg: bool) {
        if arg {
            let value = (self.loopback + self.step).min(100);
            self.change_value(value);
        }
    }

    #[mylife_action]
    fn down(&mut self, arg: bool) {
        if arg {
            let value = (self.loopback - self.step).max(0);
            self.change_value(value);
        }
    }

    #[mylife_action]
    fn set0(&mut self, arg: bool) {
        self.select(arg, 0);
    }

    #[mylife_action]
    fn set1(&mut self, arg: bool) {
        self.select(arg, 1);
    }

    #[mylife_action]
    fn set2(&mut self, arg: bool) {
        self.select(arg, 2);
    }

    #[mylife_action]
    fn set3(&mut self, arg: bool) {
        self.select(arg, 3);
    }

    #[mylife_action]
    fn set4(&mut self, arg: bool) {
        self.select(arg, 4);
    }

    #[mylife_action]
    fn set5(&mut self, arg: bool) {
        self.select(arg, 5);
    }

    #[mylife_action]
    fn set6(&mut self, arg: bool) {
        self.select(arg, 6);
    }

    #[mylife_action]
    fn set7(&mut self, arg: bool) {
        self.select(arg, 7);
    }

    #[mylife_action]
    fn set8(&mut self, arg: bool) {
        self.select(arg, 8);
    }

    #[mylife_action]
    fn set9(&mut self, arg: bool) {
        self.select(arg, 9);
    }
}

impl Percent {
    fn select(&mut self, pressed: bool, index: usize) {
        if pressed {
            self.change_value(self.values[index]);
        }
    }

    /// The value is a pulse: it carries the choice and goes back to idle, so
    /// selecting the same one twice reaches whatever is bound to it twice.
    fn change_value(&mut self, value: i64) {
        self.value.set(value);
        self.value.set(IDLE);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::{Component, TestEnv};
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-selectors.percent";

    const VALUES: [i64; 10] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90];

    fn pulse(value: i64) -> Vec<Value> {
        vec![Value::Range(-1), Value::Range(value), Value::Range(-1)]
    }

    async fn component(env: &TestEnv, step: i64) -> Component {
        env.component(PLUGIN)
            .indexed_config("value", &VALUES)
            .config("step", step)
            .start()
            .await
    }

    #[tokio::test]
    async fn it_rests_on_idle() {
        let env = TestEnv::new().await;
        let component = component(&env, 10).await;

        assert_eq!(component.state("value").await, Value::Range(-1));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn an_action_pulses_its_value_and_returns_to_idle() {
        let env = TestEnv::new().await;
        let component = component(&env, 10).await;

        component.action("set7", Value::Bool(true));
        component.wait_changes("value", &pulse(70)).await;

        // The release of a push button, which must not pulse again.
        component.action("set7", Value::Bool(false));
        component.wait_changes("value", &pulse(70)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn up_and_down_step_from_what_was_fed_back() {
        let env = TestEnv::new().await;
        let component = component(&env, 15).await;

        component.action("setValue", Value::Range(40));
        component.action("up", Value::Bool(true));
        component.wait_changes("value", &pulse(55)).await;

        // The feedback has not moved, so the next step counts from 40 again.
        component.action("down", Value::Bool(true));
        component
            .wait_changes("value", &[pulse(55), pulse(25)[1..].to_vec()].concat())
            .await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn stepping_stops_at_the_bounds() {
        let env = TestEnv::new().await;
        let component = component(&env, 30).await;

        component.action("setValue", Value::Range(90));
        component.action("up", Value::Bool(true));
        component.wait_changes("value", &pulse(100)).await;

        component.action("setValue", Value::Range(10));
        component.action("down", Value::Bool(true));
        component
            .wait_changes("value", &[pulse(100), pulse(0)[1..].to_vec()].concat())
            .await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_value_outside_the_percent_range_selects_idle() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("value", &[-5, 101, 0, 0, 0, 0, 0, 0, 0, 0])
            .config("step", 1)
            .start()
            .await;

        component.action("set0", Value::Bool(true));
        component.action("set1", Value::Bool(true));
        component.action("set2", Value::Bool(true));

        component
            .wait_changes(
                "value",
                &[
                    Value::Range(-1),
                    Value::Range(-1),
                    Value::Range(-1),
                    Value::Range(-1),
                    Value::Range(-1),
                    Value::Range(0),
                    Value::Range(-1),
                ],
            )
            .await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_step_outside_the_range_is_clamped() {
        let env = TestEnv::new().await;

        let zero = component(&env, 0).await;
        zero.action("setValue", Value::Range(40));
        zero.action("up", Value::Bool(true));
        zero.wait_changes("value", &pulse(41)).await;
        zero.terminate().await;

        let huge = component(&env, 500).await;
        huge.action("setValue", Value::Range(40));
        huge.action("up", Value::Bool(true));
        huge.wait_changes("value", &pulse(100)).await;
        huge.terminate().await;

        env.terminate().await;
    }
}
