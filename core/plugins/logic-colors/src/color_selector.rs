use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

const COLOR_MAX: i64 = 16777215;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Choisit une couleur RGB parmi 10 configurées",
    usage = "logic"
)]
pub struct ColorSelector {
    #[mylife_config]
    color0: i64,

    #[mylife_config]
    color1: i64,

    #[mylife_config]
    color2: i64,

    #[mylife_config]
    color3: i64,

    #[mylife_config]
    color4: i64,

    #[mylife_config]
    color5: i64,

    #[mylife_config]
    color6: i64,

    #[mylife_config]
    color7: i64,

    #[mylife_config]
    color8: i64,

    #[mylife_config]
    color9: i64,

    #[mylife_state(r#type = "range[0;16777215]")]
    color: State<i64>,

    /// The ten configured colors, clamped, so an action selects by index.
    colors: [i64; 10],
}

impl MylifePluginHooks for ColorSelector {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.colors = [
            self.color0,
            self.color1,
            self.color2,
            self.color3,
            self.color4,
            self.color5,
            self.color6,
            self.color7,
            self.color8,
            self.color9,
        ]
        .map(|color| color.clamp(0, COLOR_MAX));

        self.color.set(self.colors[0]);
        Ok(())
    }
}

#[mylife_actions]
impl ColorSelector {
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

impl ColorSelector {
    fn select(&mut self, pressed: bool, index: usize) {
        if pressed {
            self.color.set(self.colors[index]);
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-colors.color-selector";

    #[tokio::test]
    async fn it_starts_on_its_first_color() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("color", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
            .start()
            .await;

        assert_eq!(component.state("color").await, Value::Range(1));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn each_action_selects_its_own_color() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("color", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
            .start()
            .await;

        component.action("set9", Value::Bool(true));
        component.wait_state("color", Value::Range(10)).await;

        component.action("set4", Value::Bool(true));
        component.wait_state("color", Value::Range(5)).await;

        // The release of a push button, which must not select anything.
        component.action("set0", Value::Bool(false));
        component.wait_state("color", Value::Range(5)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_color_outside_the_range_is_clamped() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("color", &[-1, 99999999, 0, 0, 0, 0, 0, 0, 0, 0])
            .start()
            .await;

        assert_eq!(component.state("color").await, Value::Range(0));

        component.action("set1", Value::Bool(true));
        component.wait_state("color", Value::Range(16777215)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
