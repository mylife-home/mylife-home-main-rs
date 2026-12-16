use std::sync::{Arc, Mutex};

use chrono::{DateTime, Local, Utc};
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use tokio::task::JoinHandle;

use crate::engine::{Store, Subscription, clock, stores};
use crate::sky::{self, Horizon, Place, Reading, UnknownHorizon};

/// Whether the sun stands above a horizon, the twilights included.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Indique si le soleil est au-dessus de l'horizon choisi : lever et coucher, ou crépuscule civil, nautique ou astronomique",
    usage = "logic"
)]
pub struct Daylight {
    #[mylife_config(description = "Clé de la localisation à suivre")]
    key: String,

    #[mylife_config(description = "Horizon : sunrise-sunset, civil, nautical, astronomical")]
    horizon: String,

    #[mylife_state(description = "Vrai quand le soleil est au-dessus de l'horizon")]
    value: State<bool>,

    #[mylife_state(
        description = "Date du prochain passage au-dessus de l'horizon, au 1er janvier 1970 s'il n'y en a pas"
    )]
    next_rise: State<DateTime<Local>>,

    #[mylife_state(
        description = "Date du prochain passage sous l'horizon, au 1er janvier 1970 s'il n'y en a pas"
    )]
    next_set: State<DateTime<Local>>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
    parsed: Option<Horizon>,
    job: Option<Job>,
}

/// The task reading one place's sky at each crossing. Dropping it stops it.
#[derive(Debug)]
struct Job {
    place: Place,
    pending: Pending,
    handle: JoinHandle<()>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

impl MylifePluginHooks for Daylight {
    type Error = UnknownHorizon;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            horizon: String::new(),
            value: Default::default(),
            next_rise: Default::default(),
            next_set: Default::default(),
            waker,
            store: None,
            subscription: None,
            parsed: None,
            job: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.parsed = Some(self.horizon.parse()?);

        let store = stores::acquire(&self.key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));

        self.store = Some(store);

        // The location may have started first.
        self.follow_place();

        Ok(())
    }

    fn async_handler(&mut self) {
        if let Some(reading) = self.job.as_ref().and_then(|job| job.pending.take()) {
            self.show(reading);
        }

        self.follow_place();
    }
}

impl Daylight {
    /// Starts a job for the place the key now stands at, unless the one
    /// running already serves it.
    fn follow_place(&mut self) {
        let place = self.store.as_ref().and_then(|store| store.place());

        if self.job.as_ref().map(|job| job.place) == place {
            return;
        }

        self.job = None;

        let (Some(place), Some(horizon)) = (place, self.parsed) else {
            self.show(Reading {
                above: false,
                next_rise: None,
                next_set: None,
                expires: Utc::now(),
            });
            return;
        };

        let reading = sky::read(place, horizon, Utc::now());
        self.show(reading);

        let pending = Pending::default();
        let notify = {
            let waker = self.waker.clone();
            move || waker.wake()
        };

        self.job = Some(Job {
            place,
            pending: pending.clone(),
            handle: tokio::spawn(run(place, horizon, reading, pending, notify)),
        });
    }

    fn show(&mut self, reading: Reading) {
        if *self.value.get() != reading.above {
            self.value.set(reading.above);
        }

        let next_rise = reading.next_rise.unwrap_or_default().with_timezone(&Local);
        if *self.next_rise.get() != next_rise {
            self.next_rise.set(next_rise);
        }

        let next_set = reading.next_set.unwrap_or_default().with_timezone(&Local);
        if *self.next_set.get() != next_set {
            self.next_set.set(next_set);
        }
    }
}

#[mylife_actions]
impl Daylight {}

impl Drop for Daylight {
    fn drop(&mut self) {
        self.job = None;

        let Some(store) = self.store.take() else {
            return;
        };

        if let Some(subscription) = self.subscription.take() {
            store.unsubscribe(subscription);
        }

        drop(store);
        stores::release(&self.key);
    }
}

/// The latest reading the job took and the component has not collected.
#[derive(Debug, Clone, Default)]
struct Pending(Arc<Mutex<Option<Reading>>>);

impl Pending {
    fn take(&self) -> Option<Reading> {
        self.0
            .lock()
            .expect("the daylight report is poisoned")
            .take()
    }

    fn put(&self, reading: Reading) {
        *self.0.lock().expect("the daylight report is poisoned") = Some(reading);
    }
}

/// Reads the sky again each time the last reading expires, which is just
/// past each crossing, so the component is woken twice a day and no more.
async fn run<Notify: Fn()>(
    place: Place,
    horizon: Horizon,
    first: Reading,
    pending: Pending,
    notify: Notify,
) {
    let mut reading = first;

    loop {
        clock::until(reading.expires).await;

        reading = sky::read(place, horizon, Utc::now());
        tracing::debug!(?reading, "horizon crossed");

        pending.put(reading);
        notify();
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use super::*;
    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "logic-sun.daylight";

    fn unset() -> Value {
        Value::Datetime(DateTime::<Utc>::default())
    }

    #[tokio::test]
    async fn it_reads_the_sky_once_its_location_is_there() {
        let env = TestEnv::new().await;

        let daylight = env
            .component(PLUGIN)
            .config("key", "sun-daylight-follow")
            .config("horizon", "civil")
            .start()
            .await;

        assert_eq!(daylight.state("nextRise").await, unset());
        assert_eq!(daylight.state("nextSet").await, unset());

        let location = env
            .component("logic-sun.location")
            .config("key", "sun-daylight-follow")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .start()
            .await;

        let now = Utc::now();
        daylight
            .wait_state_where("nextRise", "after now", |value| {
                value.as_datetime().is_some_and(|date| date > now)
            })
            .await;

        let expected = sky::read(Place::new(48.86, 2.35).unwrap(), Horizon::Civil, now);
        assert_eq!(daylight.state("value").await, Value::Bool(expected.above));

        let next_set = daylight.state("nextSet").await.as_datetime().unwrap();
        assert!(next_set > now, "{next_set}");

        location.terminate().await;
        daylight.wait_state("nextRise", unset()).await;
        assert_eq!(daylight.state("value").await, Value::Bool(false));

        daylight.terminate().await;
        env.terminate().await;

        assert!(!is_held("sun-daylight-follow"));
    }

    #[tokio::test]
    async fn it_refuses_a_horizon_it_does_not_know() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "sun-daylight-bad")
            .config("horizon", "dusk")
            .try_start()
            .await
            .expect_err("an unknown horizon must not start")
            .to_string();

        assert!(error.contains("'dusk' is not a horizon"), "{error}");
        assert!(!is_held("sun-daylight-bad"));

        env.terminate().await;
    }
}
