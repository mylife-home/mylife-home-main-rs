use chrono::Utc;
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use thiserror::Error;

use crate::engine::Reader;
use crate::open_meteo::{AHEAD_HOURS, PAST_HOURS};

#[derive(Debug, Error)]
pub enum BadWindow {
    #[error("hours must be between 1 and {PAST_HOURS}, got {0}")]
    Hours(i64),

    #[error("ahead must be between 0 and {AHEAD_HOURS}, got {0}")]
    Ahead(i64),
}

/// Whether the garden has dried out enough to water.
///
/// Bound between a watering scheduler and its program through
/// `logic-base.bool-and`, it lets the run through only when `need` holds.
/// Without a fresh report it holds `need`, so the schedule runs as if there
/// were no weather to consult.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Bilan hydrique : pluie moins évapotranspiration sur une fenêtre, et besoin d'arroser quand il passe sous le seuil",
    usage = "logic"
)]
pub struct WaterBalance {
    #[mylife_config(description = "Clé de la source météo à suivre")]
    key: String,

    #[mylife_config(
        description = "Fenêtre passée en heures (1 à 168), idéalement l'écart entre deux arrosages"
    )]
    hours: i64,

    #[mylife_config(
        description = "Heures de pluie prévue comptées en plus (0 à 48), 0 pour ne jamais se fier à une prévision"
    )]
    ahead: i64,

    #[mylife_config(description = "Seuil en mm, négatif : arrosage quand le bilan passe dessous")]
    threshold: f64,

    #[mylife_state(
        description = "Bilan en mm : positif quand il a plus plu qu'il ne s'est évaporé, 0 sans lecture"
    )]
    balance: State<f64>,

    #[mylife_state(
        description = "Vrai quand le bilan est sous le seuil, ou sans lecture récente de moins de 6 heures"
    )]
    need: State<bool>,

    waker: WakeHandle,
    reader: Option<Reader>,
}

impl MylifePluginHooks for WaterBalance {
    type Error = BadWindow;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            hours: 0,
            ahead: 0,
            threshold: 0.0,
            balance: Default::default(),
            need: Default::default(),
            waker,
            reader: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        if !(1..=PAST_HOURS).contains(&self.hours) {
            return Err(BadWindow::Hours(self.hours));
        }

        if !(0..=AHEAD_HOURS).contains(&self.ahead) {
            return Err(BadWindow::Ahead(self.ahead));
        }

        self.reader = Some(Reader::open(&self.key, &self.waker));

        // The `need` default is false: say it holds before anything else.
        self.need.set(true);
        self.judge();

        Ok(())
    }

    fn async_handler(&mut self) {
        self.judge();
    }
}

impl WaterBalance {
    fn judge(&mut self) {
        let now = Utc::now();
        let report = self.reader.as_ref().and_then(Reader::report);

        let (balance, need) = match report {
            Some(report) => {
                let balance = tenths(report.balance(now, self.hours, self.ahead));
                (balance, !report.is_fresh(now) || balance < self.threshold)
            }
            None => (0.0, true),
        };

        if *self.balance.get() != balance {
            self.balance.set(balance);
        }

        if *self.need.get() != need {
            self.need.set(need);
        }
    }
}

#[mylife_actions]
impl WaterBalance {}

/// Rounded to the tenth of a mm, the precision of the rain measures. The
/// `+ 0.0` turns a negative zero into a plain one.
fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0 + 0.0
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::TimeDelta;
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use super::*;
    use crate::engine::stores::{self, tests::is_held};
    use crate::open_meteo::tests::report;

    const PLUGIN: &str = "driver-meteo.water-balance";

    /// Three dry July days: 4.5 mm evaporated a day, in hours ending
    /// half past, clear of the window's edges.
    fn dry_days() -> Vec<(f64, f64, f64)> {
        (0..72)
            .map(|hour| (-0.5 - hour as f64, 4.5 / 24.0, 0.0))
            .collect()
    }

    #[tokio::test]
    async fn it_waters_until_a_report_says_otherwise() {
        let env = TestEnv::new().await;

        let balance = env
            .component(PLUGIN)
            .config("key", "meteo-balance-follow")
            .config("hours", 72_i64)
            .config("ahead", 12_i64)
            .config("threshold", -8.0)
            .start()
            .await;

        assert_eq!(balance.state("need").await, Value::Bool(true));
        assert_eq!(balance.state("balance").await, Value::Float(0.0));

        let store = stores::acquire("meteo-balance-follow");
        assert!(store.claim());

        // Dry: -13.5 mm is under the threshold.
        store.publish(Arc::new(report(Utc::now(), &dry_days())));
        balance.wait_state("balance", Value::Float(-13.5)).await;
        assert_eq!(balance.state("need").await, Value::Bool(true));

        // A 10 mm storm forecast tonight brings it to -3.5.
        let mut stormy = dry_days();
        stormy.push((6.5, 0.0, 10.0));
        store.publish(Arc::new(report(Utc::now(), &stormy)));
        balance.wait_state("balance", Value::Float(-3.5)).await;
        assert_eq!(balance.state("need").await, Value::Bool(false));

        // The same report, seven hours on without a fetch, is stale.
        let stale = Utc::now() - TimeDelta::hours(7);
        store.publish(Arc::new(report(stale, &[(-1.0, 0.0, 20.0)])));
        balance.wait_state("need", Value::Bool(true)).await;

        // The source going away leaves nothing to read.
        store.publish(Arc::new(report(Utc::now(), &stormy)));
        balance.wait_state("need", Value::Bool(false)).await;
        store.vacate();
        balance.wait_state("need", Value::Bool(true)).await;
        assert_eq!(balance.state("balance").await, Value::Float(0.0));

        drop(store);
        stores::release("meteo-balance-follow");
        balance.terminate().await;
        env.terminate().await;

        assert!(!is_held("meteo-balance-follow"));
    }

    #[tokio::test]
    async fn it_refuses_a_window_past_the_report() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "meteo-balance-bad")
            .config("hours", 200_i64)
            .config("ahead", 0_i64)
            .config("threshold", -4.0)
            .try_start()
            .await
            .expect_err("a window past the report must not start")
            .to_string();

        assert!(
            error.contains("hours must be between 1 and 168, got 200"),
            "{error}"
        );

        let error = env
            .component(PLUGIN)
            .config("key", "meteo-balance-bad")
            .config("hours", 24_i64)
            .config("ahead", -1_i64)
            .config("threshold", -4.0)
            .try_start()
            .await
            .expect_err("a negative lookahead must not start")
            .to_string();

        assert!(
            error.contains("ahead must be between 0 and 48, got -1"),
            "{error}"
        );
        assert!(!is_held("meteo-balance-bad"));

        env.terminate().await;
    }

    #[test]
    fn it_rounds_to_the_tenth_without_a_negative_zero() {
        assert_eq!(tenths(-13.4999), -13.5);
        assert_eq!(tenths(2.04), 2.0);
        assert!(tenths(-0.01).is_sign_positive());
    }
}
