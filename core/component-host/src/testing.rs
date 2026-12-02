//! A harness for driving one plugin component the way the core does.
//!
//! It starts a component registry, hosts a component on it, and gives the test
//! its states and actions. What it exercises is the real path: the config is
//! translated from raw json the way a stored component config is, the
//! component is registered, its states are published, and actions arrive as
//! registry messages.
//!
//! The actor system registers its actors under fixed process-wide names, and a
//! `#[tokio::test]` runtime lives only for the test that created it, so the
//! environment cannot be shared between tests. Each one builds it and tears it
//! down, serialised by a lock. A test that panics never reaches its
//! `terminate`, so later tests in the same binary can fail to take the names:
//! fix the first failure and the rest go away.

use std::{
    collections::HashMap,
    sync::{
        Once, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use common::{
    components::registry::{self, RegistryHandle},
    utils::{
        actors::{SchedulerHandle, SpawnedActors, spawn_scheduler},
        config,
    },
};
use plugin_runtime::{
    PluginRegistration,
    runtime::{MylifePluginRuntime, Value},
};
use tokio::sync::{Mutex, MutexGuard};

use crate::{ComponentStartError, LocalComponentConfig, LocalComponentHandle, RawConfig};

/// How long a component is given to answer an action before `wait_state` gives
/// up. Under `start_paused` time is virtual, so an idle wait costs nothing.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_millis(2);

static ENV_LOCK: Mutex<()> = Mutex::const_new(());

/// A running component registry, with the plugins of every linked crate on it.
pub struct TestEnv {
    _lock: MutexGuard<'static, ()>,
    actors: SpawnedActors,
    registry: RegistryHandle,
}

impl TestEnv {
    pub async fn new() -> Self {
        init_config();

        let lock = ENV_LOCK.lock().await;

        assert!(
            RegistryHandle::new().is_err(),
            "a previous test left its environment behind, which is what happens when a test \
             panics before reaching its terminate; fix the first failure and this one goes away"
        );

        let mut actors = SpawnedActors::new().await;
        actors.add(spawn_scheduler().await);
        registry::init_pubsubs(&mut actors).await;
        registry::init_actor(&mut actors).await;

        let registry = RegistryHandle::new().expect("could not reach the component registry");

        // A component can only be added for a plugin the registry knows, so the
        // plugins go on it first, as the core does at startup.
        for plugin in plugins().values() {
            registry
                .plugin_add(None, plugin.metadata().clone())
                .await
                .expect("could not register a plugin");
        }

        Self {
            _lock: lock,
            actors,
            registry,
        }
    }

    /// Describe a component to start. `plugin` is a full plugin id, module and
    /// name, as in `logic-base.binary-to-percent`.
    pub fn component(&self, plugin: &str) -> ComponentBuilder<'_> {
        ComponentBuilder {
            env: self,
            plugin: plugin.to_owned(),
            id: next_component_id(plugin),
            config: RawConfig::new(),
        }
    }

    /// The registry the components run on, for what this harness does not cover.
    pub fn registry(&self) -> &RegistryHandle {
        &self.registry
    }

    pub async fn terminate(mut self) {
        self.actors.terminate().await;
        wait_for_names_released().await;
    }
}

/// `terminate` returns once the actors have stopped, but each one frees the
/// name it registered from its own task just afterwards, so without this the
/// next test can find the names still taken. Looking a handle up is the only
/// public way to ask.
async fn wait_for_names_released() {
    let deadline = tokio::time::Instant::now() + SETTLE_TIMEOUT;

    while RegistryHandle::new().is_ok() || SchedulerHandle::new().is_ok() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the test environment did not release its actor names"
        );

        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

pub struct ComponentBuilder<'env> {
    env: &'env TestEnv,
    plugin: String,
    id: String,
    config: RawConfig,
}

impl ComponentBuilder<'_> {
    /// Override the generated component id, which is only visible in registry
    /// errors and in what the component logs.
    pub fn id(mut self, id: &str) -> Self {
        self.id = id.to_owned();
        self
    }

    /// Set one config value, keyed as the plugin declares it: the macro turns
    /// a `used_count` field into `usedCount`.
    pub fn config(mut self, key: &str, value: impl Into<serde_json::Value>) -> Self {
        self.config.insert(key.to_owned(), value.into());
        self
    }

    /// Start the component, panicking if it does not come up.
    pub async fn start(self) -> Component {
        let plugin = self.plugin.clone();
        self.try_start()
            .await
            .unwrap_or_else(|error| panic!("could not start a '{plugin}' component: {error}"))
    }

    /// Start the component, handing back what stopped it. For the tests that
    /// are about a component refusing to start.
    pub async fn try_start(self) -> Result<Component, ComponentStartError> {
        let registry = self.env.registry.clone();

        let handle = LocalComponentHandle::start(LocalComponentConfig {
            id: self.id.clone(),
            plugin: plugin(&self.plugin),
            config: self.config,
            registry: registry.clone(),
        })
        .await?;

        Ok(Component {
            id: self.id,
            handle,
            registry,
        })
    }
}

/// One hosted component.
#[derive(Debug)]
pub struct Component {
    id: String,
    handle: LocalComponentHandle,
    registry: RegistryHandle,
}

impl Component {
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Every state the component has published.
    pub async fn states(&self) -> HashMap<String, Option<Value>> {
        self.registry
            .get_component(self.id.clone())
            .await
            .unwrap_or_else(|error| panic!("component '{}' is not registered: {error}", self.id))
            .state
    }

    /// One state, as it stands now. States published at startup are already
    /// there when `start` returns; a state an action changes needs
    /// `wait_state`, since the action travels through two actors.
    pub async fn state(&self, name: &str) -> Value {
        let states = self.states().await;

        let Some(state) = states.get(name) else {
            let known: Vec<&String> = states.keys().collect();
            panic!(
                "component '{}' has no state '{name}', only {known:?}",
                self.id
            );
        };

        state
            .clone()
            .unwrap_or_else(|| panic!("state '{name}' of '{}' has no value yet", self.id))
    }

    /// Execute an action, keyed as the plugin declares it: the macro turns a
    /// `set_value` method into `setValue`. It returns as soon as the action is
    /// posted, so assert on the result with `wait_state`.
    pub fn action(&self, name: &str, value: Value) {
        self.registry
            .component_execute_action(self.id.clone(), name.to_owned(), value);
    }

    /// Wait for a state to reach a value, panicking with what it held instead.
    pub async fn wait_state(&self, name: &str, expected: Value) {
        let deadline = tokio::time::Instant::now() + SETTLE_TIMEOUT;
        let mut last = None;

        while tokio::time::Instant::now() < deadline {
            let state = self.states().await.get(name).cloned().flatten();

            if state.as_ref() == Some(&expected) {
                return;
            }

            last = state;
            tokio::time::sleep(POLL_INTERVAL).await;
        }

        panic!(
            "state '{name}' of '{}' never became {expected:?}, it holds {last:?}",
            self.id
        );
    }

    pub async fn terminate(self) {
        self.handle.terminate().await;
    }
}

/// The config is a process-wide `OnceLock`, and the harness only needs the
/// section `SpawnedActors` reads.
fn init_config() {
    static INIT: Once = Once::new();
    INIT.call_once(|| config::init_from_str("[observability]\n", "test harness"));
}

/// Every plugin linked into this test binary, indexed by id the way the core
/// indexes them at startup. `inventory` collects them at link time, so a
/// plugin crate testing itself finds its own without naming them.
fn plugins() -> &'static HashMap<String, Box<dyn MylifePluginRuntime>> {
    static PLUGINS: OnceLock<HashMap<String, Box<dyn MylifePluginRuntime>>> = OnceLock::new();

    PLUGINS.get_or_init(|| {
        PluginRegistration::runtimes()
            .into_iter()
            .map(|runtime| (runtime.metadata().id().to_owned(), runtime))
            .collect()
    })
}

/// An id no linked plugin answers to is a mistake in the test, not something
/// to assert on, so this panics with what is linked in.
fn plugin(id: &str) -> &'static dyn MylifePluginRuntime {
    match plugins().get(id) {
        Some(runtime) => &**runtime,
        None => {
            let known: Vec<&String> = plugins().keys().collect();
            panic!("no plugin '{id}' is linked into this test binary, only {known:?}");
        }
    }
}

fn next_component_id(plugin: &str) -> String {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{}-{count}", plugin.replace('.', "-"))
}
