use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

/// Where hue 0 sits on the color wheel, in degrees: blue rather than red.
const HUE_ORIGIN: f64 = 240.0;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit teinte, luminosité et blanc en composantes rouge, vert et bleu",
    usage = "logic"
)]
pub struct HueToRgb {
    #[mylife_state(r#type = "range[0;100]")]
    red: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    green: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    blue: State<i64>,

    #[mylife_state]
    white: State<bool>,

    #[mylife_state(r#type = "range[0;255]")]
    hue: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    brightness: State<i64>,
}

impl MylifePluginHooks for HueToRgb {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.compute();
        Ok(())
    }
}

#[mylife_actions]
impl HueToRgb {
    #[mylife_action]
    fn set_white(&mut self, arg: bool) {
        self.white.set(arg);
        self.compute();
    }

    #[mylife_action(r#type = "range[0;255]")]
    fn set_hue(&mut self, arg: i64) {
        self.hue.set(arg);
        self.compute();
    }

    #[mylife_action(r#type = "range[0;100]")]
    fn set_brightness(&mut self, arg: i64) {
        self.brightness.set(arg);
        self.compute();
    }
}

impl HueToRgb {
    fn compute(&mut self) {
        let brightness = *self.brightness.get();

        if *self.white.get() {
            self.red.set(brightness);
            self.green.set(brightness);
            self.blue.set(brightness);
            return;
        }

        let hue = ((*self.hue.get() as f64) * 360.0 / 255.0 + HUE_ORIGIN) % 360.0;
        let (red, green, blue) = hsv_to_rgb(hue, 1.0, brightness as f64 / 100.0);

        self.red.set(percent(red));
        self.green.set(percent(green));
        self.blue.set(percent(blue));
    }
}

fn percent(component: f64) -> i64 {
    ((component * 100.0) as i64).clamp(0, 100)
}

/// <http://en.wikipedia.org/wiki/HSL_color_space>, with `hue` in degrees and
/// both `saturation` and `value` in 0..=1.
fn hsv_to_rgb(hue: f64, saturation: f64, value: f64) -> (f64, f64, f64) {
    let sector = hue / 60.0;
    let chroma = value * saturation;
    let second = chroma * (1.0 - ((sector % 2.0) - 1.0).abs());

    match sector as i64 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        5 => (chroma, 0.0, second),
        _ => (0.0, 0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-colors.hue-to-rgb";

    #[tokio::test]
    async fn it_starts_black() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(component.state("red").await, Value::Range(0));
        assert_eq!(component.state("green").await, Value::Range(0));
        assert_eq!(component.state("blue").await, Value::Range(0));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn white_puts_the_brightness_on_every_channel() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setBrightness", Value::Range(60));
        component.action("setWhite", Value::Bool(true));
        component.wait_state("red", Value::Range(60)).await;

        assert_eq!(component.state("green").await, Value::Range(60));
        assert_eq!(component.state("blue").await, Value::Range(60));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn hue_zero_is_blue_at_full_brightness() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setBrightness", Value::Range(100));
        component.wait_state("blue", Value::Range(100)).await;

        assert_eq!(component.state("red").await, Value::Range(0));
        assert_eq!(component.state("green").await, Value::Range(0));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn two_thirds_round_the_wheel_is_green() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setBrightness", Value::Range(100));
        // 170 of 255 lands on 120 degrees, two thirds of the wheel past blue.
        component.action("setHue", Value::Range(170));
        component.wait_state("green", Value::Range(100)).await;

        assert_eq!(component.state("red").await, Value::Range(0));
        assert_eq!(component.state("blue").await, Value::Range(0));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn every_hue_stays_inside_the_percent_range() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setBrightness", Value::Range(100));

        for hue in 0..=255 {
            component.action("setHue", Value::Range(hue));
        }

        component.wait_state("hue", Value::Range(255)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
