use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Choisit un programme parmi 10 configurés",
    usage = "logic"
)]
pub struct ProgramSelector {
    #[mylife_config]
    program0: String,

    #[mylife_config]
    program1: String,

    #[mylife_config]
    program2: String,

    #[mylife_config]
    program3: String,

    #[mylife_config]
    program4: String,

    #[mylife_config]
    program5: String,

    #[mylife_config]
    program6: String,

    #[mylife_config]
    program7: String,

    #[mylife_config]
    program8: String,

    #[mylife_config]
    program9: String,

    #[mylife_state]
    program: State<String>,
}

impl MylifePluginHooks for ProgramSelector {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.program.set(self.program0.clone());
        Ok(())
    }
}

#[mylife_actions]
impl ProgramSelector {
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

impl ProgramSelector {
    fn select(&mut self, pressed: bool, index: usize) {
        if pressed {
            let program = self.configured(index).to_owned();
            self.program.set(program);
        }
    }

    /// The program one action selects. A program string can be long, so the
    /// config fields are the only copy of one.
    fn configured(&self, index: usize) -> &str {
        match index {
            0 => &self.program0,
            1 => &self.program1,
            2 => &self.program2,
            3 => &self.program3,
            4 => &self.program4,
            5 => &self.program5,
            6 => &self.program6,
            7 => &self.program7,
            8 => &self.program8,
            9 => &self.program9,
            index => unreachable!("no action selects program {index}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-colors.program-selector";

    const PROGRAMS: [&str; 10] = [
        "sunrise", "day", "sunset", "night", "party", "movie", "reading", "dinner", "away",
        "holiday",
    ];

    fn program(name: &str) -> Value {
        Value::Text(String::from(name))
    }

    #[tokio::test]
    async fn it_starts_on_its_first_program() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("program", &PROGRAMS)
            .start()
            .await;

        assert_eq!(component.state("program").await, program("sunrise"));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn each_action_selects_its_own_program() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .indexed_config("program", &PROGRAMS)
            .start()
            .await;

        component.action("set4", Value::Bool(true));
        component.wait_state("program", program("party")).await;

        component.action("set9", Value::Bool(true));
        component.wait_state("program", program("holiday")).await;

        // The release of a push button, which must not select anything.
        component.action("set0", Value::Bool(false));
        component.wait_state("program", program("holiday")).await;

        component.terminate().await;
        env.terminate().await;
    }
}
