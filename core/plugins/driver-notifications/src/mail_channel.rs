use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, WakeHandle};

use crate::engine::{self, channels};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "canal d'envoi de notifications par mail",
    usage = "actuator"
)]
pub struct MailChannel {
    #[mylife_config(description = "Clé du canal")]
    key: String,

    #[mylife_config(name = "smtpServer", description = "Serveur SMTP")]
    smtp_server: String,

    #[mylife_config(name = "smtpPort", description = "Port SMTP")]
    smtp_port: i64,

    #[mylife_config(description = "Nom de connexion au serveur")]
    user: String,

    #[mylife_config(description = "Mot de passe de connexion au serveur")]
    pass: String,

    #[mylife_config(description = "Emetteur")]
    from: String,

    #[mylife_config(description = "Liste de destinataires séparés par ';'")]
    to: String,
}

impl MylifePluginHooks for MailChannel {
    type Error = engine::MailError;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let channel = engine::MailChannel::new(
            &self.smtp_server,
            self.smtp_port,
            &self.user,
            &self.pass,
            &self.from,
            &self.to,
        )?;

        channels::register(&self.key, Arc::new(channel));
        Ok(())
    }
}

#[mylife_actions]
impl MailChannel {}

impl Drop for MailChannel {
    fn drop(&mut self) {
        channels::unregister(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::{Component, TestEnv};

    use crate::engine::channels::tests::is_registered;

    const PLUGIN: &str = "driver-notifications.mail-channel";

    async fn channel(env: &TestEnv, key: &str, from: &str, to: &str) -> Component {
        env.component(PLUGIN)
            .config("key", key)
            .config("smtpServer", "smtp.example.com")
            .config("smtpPort", 587)
            .config("user", "user")
            .config("pass", "pass")
            .config("from", from)
            .config("to", to)
            .start()
            .await
    }

    #[tokio::test]
    async fn it_holds_its_key_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;
        let component = channel(&env, "mail-test", "from@example.com", "to@example.com").await;

        assert!(is_registered("mail-test"));

        component.terminate().await;
        env.terminate().await;

        assert!(!is_registered("mail-test"));
    }

    #[tokio::test]
    async fn an_address_that_does_not_read_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "mail-test-bad")
            .config("smtpServer", "smtp.example.com")
            .config("smtpPort", 587)
            .config("user", "user")
            .config("pass", "pass")
            .config("from", "nonsense")
            .config("to", "to@example.com")
            .try_start()
            .await
            .expect_err("an address that does not read must not start")
            .to_string();

        assert!(
            error.contains("'nonsense' is not a mail address"),
            "{error}"
        );
        assert!(!is_registered("mail-test-bad"));

        env.terminate().await;
    }
}
