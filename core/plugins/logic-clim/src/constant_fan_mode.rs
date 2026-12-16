use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{
    MylifePlugin, MylifePluginHooks, State, WakeHandle, metadata::Type, runtime::Value,
};
use thiserror::Error;

/// The state is typed as an enum, and the runtime panics on a value outside
/// it, so a mistyped config has to stop the component instead.
#[derive(Debug, Error)]
#[error("'{value}' is not a fan mode, expected {expected}")]
pub struct UnknownFanMode {
    value: String,
    expected: Type,
}

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Mode de ventilation constant, fixé par la configuration",
    usage = "logic"
)]
pub struct ConstantFanMode {
    #[mylife_config(
        name = "value",
        description = "One of \"auto\", \"high\", \"low\", \"medium\", \"quiet\""
    )]
    config_value: String,

    #[mylife_state(r#type = "enum{auto,high,low,medium,quiet}")]
    value: State<String>,
}

impl MylifePluginHooks for ConstantFanMode {
    type Error = UnknownFanMode;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let declared = Self::state_type("value");

        if !Value::Enum(self.config_value.clone()).is_valid(declared) {
            return Err(UnknownFanMode {
                value: self.config_value.clone(),
                expected: declared.clone(),
            });
        }

        self.value.set(self.config_value.clone());
        Ok(())
    }
}

#[mylife_actions]
impl ConstantFanMode {}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.constant-fan-mode";

    #[tokio::test]
    async fn it_publishes_its_configured_mode() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("value", "quiet").start().await;

        assert_eq!(
            component.state("value").await,
            Value::Enum(String::from("quiet"))
        );

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_mode_outside_the_enum_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("value", "warp")
            .try_start()
            .await
            .expect_err("a mode outside the enum must not start");

        let error = error.to_string();
        assert!(error.contains("'warp' is not a fan mode"), "{error}");
        // The modes come from what the state declares, not from a second list.
        assert!(
            error.contains("expected enum{auto,high,low,medium,quiet}"),
            "{error}"
        );

        env.terminate().await;
    }
}
