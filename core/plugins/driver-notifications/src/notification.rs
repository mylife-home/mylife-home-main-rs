use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, WakeHandle};

use crate::engine::channels;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Notification a émettre", usage = "actuator")]
pub struct Notification {
    #[mylife_config(
        name = "channelKey",
        description = "Clé du canal sur lequel émettre la notification"
    )]
    channel_key: String,

    #[mylife_config(description = "Titre de la notification")]
    title: String,

    #[mylife_config(description = "Texte de la notification")]
    text: String,
}

impl MylifePluginHooks for Notification {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl Notification {
    #[mylife_action(description = "Déclenchement de l'émission de la notification")]
    fn trigger(&mut self, arg: bool) {
        if arg {
            channels::send(&self.channel_key, &self.title, &self.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{Arc, Mutex},
        time::Duration,
    };

    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::channels::{self, Channel};

    const PLUGIN: &str = "driver-notifications.notification";

    #[derive(Debug, Default)]
    struct Recorder(Mutex<Vec<(String, String)>>);

    impl Recorder {
        fn sent(&self) -> Vec<(String, String)> {
            self.0.lock().expect("the recorder is poisoned").clone()
        }

        /// An action travels through two actors, so what it emits is not there
        /// the moment the action is posted.
        async fn wait_for_one(&self) -> (String, String) {
            for _ in 0..500 {
                if let Some(sent) = self.sent().first() {
                    return sent.clone();
                }

                tokio::time::sleep(Duration::from_millis(2)).await;
            }

            panic!("the channel was never sent anything");
        }
    }

    impl Channel for Recorder {
        fn send(&self, title: &str, text: &str) {
            self.0
                .lock()
                .expect("the recorder is poisoned")
                .push((title.to_owned(), text.to_owned()));
        }
    }

    #[tokio::test]
    async fn a_trigger_reaches_the_channel_its_key_names() {
        let recorder = Arc::new(Recorder::default());
        channels::register("notification-test", recorder.clone());

        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("channelKey", "notification-test")
            .config("title", "Alarme")
            .config("text", "Détection au garage")
            .start()
            .await;

        component.action("trigger", Value::Bool(true));
        // The release of a push button, which must not emit a second time.
        component.action("trigger", Value::Bool(false));

        assert_eq!(
            recorder.wait_for_one().await,
            (String::from("Alarme"), String::from("Détection au garage"))
        );

        component.terminate().await;
        env.terminate().await;

        assert_eq!(recorder.sent().len(), 1, "{:?}", recorder.sent());

        channels::unregister("notification-test");
    }

    #[tokio::test]
    async fn a_key_no_channel_answers_to_leaves_the_component_running() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("channelKey", "notification-test-missing")
            .config("title", "title")
            .config("text", "text")
            .start()
            .await;

        component.action("trigger", Value::Bool(true));

        component.terminate().await;
        env.terminate().await;
    }
}
