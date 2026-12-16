use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::{Effect, ProgramError, SmartTimer};

#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Exécute un programme temporisé sur des sorties en pourcentage",
    usage = "logic"
)]
pub struct SmartTimerPercent {
    #[mylife_config(
        name = "initProgram",
        description = "Programme executé à l'initialisation du composant. Ex: \"o*-0\" (Ne doit pas contenir de wait)"
    )]
    config_init_program: String,

    #[mylife_config(
        name = "triggerProgram",
        description = "Programme principal, lancé sur déclencheur. Ex: \"o0-50 w-1s o0-100 o1-50 w-1s o0-0 o1-0\""
    )]
    config_trigger_program: String,

    #[mylife_config(
        name = "cancelProgram",
        description = "Programme executé à l'arrêt de triggerProgram. Ex: \"o*-0\" (Ne doit pas contenir de wait)"
    )]
    config_cancel_program: String,

    #[mylife_state(description = "Temps total du programme, en secondes")]
    total_time: State<f64>,

    #[mylife_state(description = "Temps écoulé du programme, en secondes")]
    progress_time: State<f64>,

    #[mylife_state(
        r#type = "range[0;100]",
        description = "Pourcentage du programme accompli"
    )]
    progress: State<i64>,

    #[mylife_state]
    running: State<bool>,

    #[mylife_state(r#type = "range[0;100]")]
    output0: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output1: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output2: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output3: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output4: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output5: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output6: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output7: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output8: State<i64>,

    #[mylife_state(r#type = "range[0;100]")]
    output9: State<i64>,

    waker: WakeHandle,
    timer: Option<SmartTimer<i64>>,
}

impl MylifePluginHooks for SmartTimerPercent {
    type Error = ProgramError;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            config_init_program: String::new(),
            config_trigger_program: String::new(),
            config_cancel_program: String::new(),
            total_time: Default::default(),
            progress_time: Default::default(),
            progress: Default::default(),
            running: Default::default(),
            output0: Default::default(),
            output1: Default::default(),
            output2: Default::default(),
            output3: Default::default(),
            output4: Default::default(),
            output5: Default::default(),
            output6: Default::default(),
            output7: Default::default(),
            output8: Default::default(),
            output9: Default::default(),
            waker,
            timer: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let timer = SmartTimer::new(
            self.waker.clone(),
            &self.config_init_program,
            &self.config_trigger_program,
            &self.config_cancel_program,
            parse_output,
        )?;

        self.total_time.set(timer.total_time().as_secs_f64());

        let effects = timer.init();
        self.timer = Some(timer);
        self.apply(effects);

        Ok(())
    }

    fn async_handler(&mut self) {
        let effects = self.timer().poll();
        self.apply(effects);
    }
}

#[mylife_actions]
impl SmartTimerPercent {
    #[mylife_action]
    fn trigger(&mut self, arg: bool) {
        if arg {
            let effects = self.timer().trigger();
            self.apply(effects);
        }
    }

    #[mylife_action]
    fn cancel(&mut self, arg: bool) {
        if arg {
            let effects = self.timer().cancel();
            self.apply(effects);
        }
    }

    #[mylife_action]
    fn toggle(&mut self, arg: bool) {
        if arg {
            let effects = self.timer().toggle();
            self.apply(effects);
        }
    }
}

impl SmartTimerPercent {
    fn timer(&mut self) -> &mut SmartTimer<i64> {
        self.timer.as_mut().expect("the timer is built during init")
    }

    fn apply(&mut self, effects: Vec<Effect<i64>>) {
        for effect in effects {
            match effect {
                Effect::Output { index, value } => self.set_output(index, value),
                Effect::Running(running) => self.running.set(running),
                Effect::Progress { percent, elapsed } => {
                    self.progress.set(percent);
                    self.progress_time.set(elapsed.as_secs_f64());
                }
            }
        }
    }

    fn set_output(&mut self, index: usize, value: i64) {
        let output = match index {
            0 => &mut self.output0,
            1 => &mut self.output1,
            2 => &mut self.output2,
            3 => &mut self.output3,
            4 => &mut self.output4,
            5 => &mut self.output5,
            6 => &mut self.output6,
            7 => &mut self.output7,
            8 => &mut self.output8,
            9 => &mut self.output9,
            index => unreachable!("no output {index}"),
        };

        output.set(value);
    }
}

fn parse_output(value: &str) -> Result<i64, String> {
    let Ok(percent) = value.parse::<i64>() else {
        return Err(format!("'{value}' is not a percentage"));
    };

    if !(0..=100).contains(&percent) {
        return Err(format!("'{value}' is outside 0 to 100"));
    }

    Ok(percent)
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::{Component, TestEnv};
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-timers.smart-timer-percent";

    async fn timer(env: &TestEnv, init: &str, trigger: &str, cancel: &str) -> Component {
        env.component(PLUGIN)
            .config("initProgram", init)
            .config("triggerProgram", trigger)
            .config("cancelProgram", cancel)
            .start()
            .await
    }

    #[tokio::test(start_paused = true)]
    async fn it_walks_a_program_of_percentages() {
        let env = TestEnv::new().await;
        let component = timer(&env, "o*-0", "o0-50 w-1s o0-100", "o*-0").await;

        assert_eq!(component.state("output0").await, Value::Range(0));

        component.action("trigger", Value::Bool(true));

        component
            .wait_changes(
                "output0",
                &[Value::Range(0), Value::Range(50), Value::Range(100)],
            )
            .await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_percentage_outside_the_range_refuses_to_start() {
        let env = TestEnv::new().await;

        let cases = [
            ("o0-101", "'101' is outside 0 to 100"),
            ("o0-half", "'half' is not a percentage"),
        ];

        for (program, expected) in cases {
            let error = env
                .component(PLUGIN)
                .config("initProgram", "")
                .config("triggerProgram", program)
                .config("cancelProgram", "")
                .try_start()
                .await
                .expect_err(program)
                .to_string();

            assert!(error.contains(expected), "{program}: {error}");
        }

        env.terminate().await;
    }
}
