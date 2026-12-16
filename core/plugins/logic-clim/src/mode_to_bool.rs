use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{
    MylifePlugin, MylifePluginHooks, State, WakeHandle, metadata::Type, runtime::Value,
};
use thiserror::Error;

/// A value outside the enum can never arrive on the action, so a component
/// configured with one would publish false for ever.
#[derive(Debug, Error)]
#[error("'{value}' is not a mode, expected {expected}")]
pub struct UnknownMode {
    value: String,
    expected: Type,
}

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Vrai quand le mode de climatisation reçu est celui configuré",
    usage = "logic"
)]
pub struct ModeToBool {
    #[mylife_config(
        name = "trueValue",
        description = "One of 'cool', 'dry', 'fan-only', 'heat', 'heat-cool', 'off'"
    )]
    true_value: String,

    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for ModeToBool {
    type Error = UnknownMode;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let declared = Self::action_type("setValue");

        if !Value::Enum(self.true_value.clone()).is_valid(declared) {
            return Err(UnknownMode {
                value: self.true_value.clone(),
                expected: declared.clone(),
            });
        }

        Ok(())
    }
}

#[mylife_actions]
impl ModeToBool {
    #[mylife_action(r#type = "enum{cool,dry,fan-only,heat,heat-cool,off}")]
    fn set_value(&mut self, arg: String) {
        self.value.set(arg == self.true_value);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.mode-to-bool";

    #[tokio::test]
    async fn only_the_configured_mode_is_true() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("trueValue", "heat")
            .start()
            .await;

        assert_eq!(component.state("value").await, Value::Bool(false));

        component.action("setValue", Value::Enum(String::from("heat")));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("setValue", Value::Enum(String::from("cool")));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_mode_outside_the_enum_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("trueValue", "warm")
            .try_start()
            .await
            .expect_err("a mode outside the enum must not start");

        let error = error.to_string();
        assert!(error.contains("'warm' is not a mode"), "{error}");
        // The modes come from what the action declares, not from a second list.
        assert!(
            error.contains("expected enum{cool,dry,fan-only,heat,heat-cool,off}"),
            "{error}"
        );

        env.terminate().await;
    }
}
