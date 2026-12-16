use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

const HUE_MAX: i64 = 255;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Choisit une teinte parmi 10 configurées, ou le blanc",
    usage = "logic"
)]
pub struct HueSelector {
    #[mylife_config]
    hue0: i64,

    #[mylife_config]
    hue1: i64,

    #[mylife_config]
    hue2: i64,

    #[mylife_config]
    hue3: i64,

    #[mylife_config]
    hue4: i64,

    #[mylife_config]
    hue5: i64,

    #[mylife_config]
    hue6: i64,

    #[mylife_config]
    hue7: i64,

    #[mylife_config]
    hue8: i64,

    #[mylife_config]
    hue9: i64,

    #[mylife_state(r#type = "range[0;255]")]
    hue: State<i64>,

    #[mylife_state]
    white: State<bool>,

    /// The ten configured hues, clamped, so an action selects by index.
    hues: [i64; 10],
}

impl MylifePluginHooks for HueSelector {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.hues = [
            self.hue0, self.hue1, self.hue2, self.hue3, self.hue4, self.hue5, self.hue6, self.hue7,
            self.hue8, self.hue9,
        ]
        .map(|hue| hue.clamp(0, HUE_MAX));

        self.hue.set(self.hues[0]);
        Ok(())
    }
}

#[mylife_actions]
impl HueSelector {
    #[mylife_action]
    fn set_white(&mut self, arg: bool) {
        if arg {
            self.white.set(true);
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

impl HueSelector {
    fn select(&mut self, pressed: bool, index: usize) {
        if pressed {
            self.white.set(false);
            self.hue.set(self.hues[index]);
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-colors.hue-selector";

    const HUES: [i64; 10] = [0, 25, 50, 75, 100, 125, 150, 175, 200, 225];

    #[tokio::test]
    async fn it_starts_on_its_first_hue_in_color() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("hue", &HUES)
            .start()
            .await;

        assert_eq!(component.state("hue").await, Value::Range(0));
        assert_eq!(component.state("white").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn selecting_a_hue_leaves_white() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("hue", &HUES)
            .start()
            .await;

        component.action("setWhite", Value::Bool(true));
        component.wait_state("white", Value::Bool(true)).await;

        component.action("set7", Value::Bool(true));
        component.wait_state("hue", Value::Range(175)).await;
        assert_eq!(component.state("white").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_release_changes_nothing() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("hue", &HUES)
            .start()
            .await;

        component.action("setWhite", Value::Bool(true));
        component.wait_state("white", Value::Bool(true)).await;

        component.action("setWhite", Value::Bool(false));
        component.action("set3", Value::Bool(false));
        component.wait_state("white", Value::Bool(true)).await;
        assert_eq!(component.state("hue").await, Value::Range(0));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_hue_outside_the_range_is_clamped() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("hue", &[-10, 300, 0, 0, 0, 0, 0, 0, 0, 0])
            .start()
            .await;

        assert_eq!(component.state("hue").await, Value::Range(0));

        component.action("set1", Value::Bool(true));
        component.wait_state("hue", Value::Range(255)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
