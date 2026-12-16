use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::{Effect, ProgramError, SmartTimer};

#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Exécute un programme temporisé sur des sorties booléennes",
    usage = "logic"
)]
pub struct SmartTimerBinary {
    #[mylife_config(
        name = "initProgram",
        description = "Programme executé à l'initialisation du composant. Ex: \"o*-off\" (Ne doit pas contenir de wait)"
    )]
    config_init_program: String,

    #[mylife_config(
        name = "triggerProgram",
        description = "Programme principal, lancé sur déclencheur. Ex: \"o0-on w-1s o0-off o1-on w-1s o1-off\""
    )]
    config_trigger_program: String,

    #[mylife_config(
        name = "cancelProgram",
        description = "Programme executé à l'arrêt de triggerProgram. Ex: \"o*-off\" (Ne doit pas contenir de wait)"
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

    #[mylife_state]
    output0: State<bool>,

    #[mylife_state]
    output1: State<bool>,

    #[mylife_state]
    output2: State<bool>,

    #[mylife_state]
    output3: State<bool>,

    #[mylife_state]
    output4: State<bool>,

    #[mylife_state]
    output5: State<bool>,

    #[mylife_state]
    output6: State<bool>,

    #[mylife_state]
    output7: State<bool>,

    #[mylife_state]
    output8: State<bool>,

    #[mylife_state]
    output9: State<bool>,

    waker: WakeHandle,
    timer: Option<SmartTimer<bool>>,
}

impl MylifePluginHooks for SmartTimerBinary {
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
impl SmartTimerBinary {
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

impl SmartTimerBinary {
    fn timer(&mut self) -> &mut SmartTimer<bool> {
        self.timer.as_mut().expect("the timer is built during init")
    }

    fn apply(&mut self, effects: Vec<Effect<bool>>) {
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

    fn set_output(&mut self, index: usize, value: bool) {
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

fn parse_output(value: &str) -> Result<bool, String> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        other => Err(format!("'{other}' is not on or off")),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use core_component_host::testing::{Component, TestEnv};
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-timers.smart-timer-binary";

    const OFF: Value = Value::Bool(false);
    const ON: Value = Value::Bool(true);

    async fn timer(env: &TestEnv, init: &str, trigger: &str, cancel: &str) -> Component {
        env.component(PLUGIN)
            .config("initProgram", init)
            .config("triggerProgram", trigger)
            .config("cancelProgram", cancel)
            .start()
            .await
    }

    #[tokio::test(start_paused = true)]
    async fn it_starts_on_its_init_program() {
        let env = TestEnv::new().await;
        let component = timer(&env, "o0-on o9-on", "", "").await;

        assert_eq!(component.state("output0").await, ON);
        assert_eq!(component.state("output9").await, ON);
        assert_eq!(component.state("output1").await, OFF);
        assert_eq!(component.state("totalTime").await, Value::Float(0.0));

        component.terminate().await;
        env.terminate().await;
    }

    /// `o*` reaches the first eight outputs. The last two answer only to their
    /// own step.
    #[tokio::test(start_paused = true)]
    async fn a_broadcast_leaves_the_last_two_outputs_alone() {
        let env = TestEnv::new().await;
        let component = timer(&env, "o*-on", "", "").await;

        for index in 0..8 {
            assert_eq!(component.state(&format!("output{index}")).await, ON);
        }

        assert_eq!(component.state("output8").await, OFF);
        assert_eq!(component.state("output9").await, OFF);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn it_walks_the_trigger_program_in_order() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "o0-on w-1s o0-off o1-on", "").await;

        assert_eq!(component.state("totalTime").await, Value::Float(1.0));

        component.action("trigger", ON);

        component.wait_changes("output0", &[OFF, ON, OFF]).await;
        component.wait_changes("output1", &[OFF, ON]).await;
        component.wait_changes("running", &[OFF, ON, OFF]).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn progress_climbs_while_it_waits_and_resets_at_the_end() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "w-4s", "").await;

        assert_eq!(component.state("totalTime").await, Value::Float(4.0));

        component.action("trigger", ON);

        // Longer than the program, which outlasts what `wait_changes` allows.
        tokio::time::sleep(Duration::from_secs(6)).await;

        assert_eq!(
            component.changes("progress"),
            vec![
                Value::Range(0),
                Value::Range(25),
                Value::Range(50),
                Value::Range(75),
                Value::Range(100),
                Value::Range(0),
            ]
        );

        assert_eq!(
            component.changes("progressTime"),
            vec![
                Value::Float(0.0),
                Value::Float(1.0),
                Value::Float(2.0),
                Value::Float(3.0),
                Value::Float(4.0),
                Value::Float(0.0),
            ]
        );

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn cancelling_interrupts_the_program_and_runs_the_cancel_one() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "o0-on w-10s o0-off", "o*-off o9-off").await;

        component.action("trigger", ON);
        component.wait_state("output0", ON).await;

        component.action("cancel", ON);
        component.wait_changes("output0", &[OFF, ON, OFF]).await;
        component.wait_changes("running", &[OFF, ON, OFF]).await;

        // The wait never ran out, so nothing else came of the program.
        tokio::time::sleep(Duration::from_secs(20)).await;
        assert_eq!(component.changes("output0"), vec![OFF, ON, OFF]);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn cancelling_an_idle_timer_does_nothing() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "o0-on", "o0-off o1-on").await;

        component.action("cancel", ON);
        tokio::time::sleep(Duration::from_secs(1)).await;

        assert_eq!(component.changes("output1"), vec![OFF]);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn toggle_starts_then_stops() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "o0-on w-10s o0-off", "o*-off").await;

        component.action("toggle", ON);
        component.wait_state("running", ON).await;

        component.action("toggle", ON);
        component.wait_state("running", OFF).await;
        assert_eq!(component.state("output0").await, OFF);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_release_runs_nothing() {
        let env = TestEnv::new().await;
        let component = timer(&env, "", "o0-on", "").await;

        component.action("trigger", OFF);
        component.action("toggle", OFF);
        component.action("cancel", OFF);
        tokio::time::sleep(Duration::from_secs(1)).await;

        assert_eq!(component.changes("output0"), vec![OFF]);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_program_that_does_not_read_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("initProgram", "")
            .config("triggerProgram", "o0-maybe")
            .config("cancelProgram", "")
            .try_start()
            .await
            .expect_err("a program that does not read must not start")
            .to_string();

        assert!(error.contains("invalid step 'o0-maybe'"), "{error}");
        assert!(error.contains("'maybe' is not on or off"), "{error}");

        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_wait_outside_the_trigger_program_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("initProgram", "w-1s")
            .config("triggerProgram", "")
            .config("cancelProgram", "")
            .try_start()
            .await
            .expect_err("a wait in the init program must not start")
            .to_string();

        assert!(error.contains("a wait is not allowed"), "{error}");

        env.terminate().await;
    }
}
