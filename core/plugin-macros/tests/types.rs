use std::{convert::Infallible, sync::Arc};

use chrono::{DateTime, Utc};

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{
    MylifePlugin, MylifePluginHooks, State, WakeHandle,
    metadata::{PluginUsage, Type},
    runtime::MylifePluginRuntime,
};

use crate::utils::TestMetadata;

mod utils;

#[derive(MylifePlugin, Default, Debug)]
#[mylife_plugin(
    name = "plugin-name",
    description = "plugin description",
    usage = "logic"
)]
struct TestPlugin {
    #[mylife_state(
        name = "stateRange",
        description = "state description",
        r#type = "range[0;42]"
    )]
    state_range: State<i64>,

    #[mylife_state(name = "stateText", description = "state description", r#type = "text")]
    state_text: State<String>,

    #[mylife_state(
        name = "stateFloat",
        description = "state description",
        r#type = "float"
    )]
    state_float: State<f64>,

    #[mylife_state(name = "stateBool", description = "state description", r#type = "bool")]
    state_bool: State<bool>,

    #[mylife_state(
        name = "stateEnum",
        description = "state description",
        r#type = "enum{one,two,three}"
    )]
    state_enum: State<String>,

    #[mylife_state(
        name = "stateDatetime",
        description = "state description",
        r#type = "datetime"
    )]
    state_datetime: State<DateTime<Utc>>,
}

impl MylifePluginHooks for TestPlugin {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        TestPlugin::default()
    }

    fn init(&mut self) -> Result<(), Infallible> {
        Ok(())
    }
}

#[mylife_actions]
impl TestPlugin {
    #[mylife_action(
        name = "actionEnum",
        description = "action description",
        r#type = "enum{one,two,three}"
    )]
    fn action_enum(&mut self, _arg: String) {}

    #[mylife_action(
        name = "actionDatetime",
        description = "action description",
        r#type = "datetime"
    )]
    fn action_datetime(&mut self, _arg: DateTime<Utc>) {}
}

#[test]
fn test_typing() {
    let runtime: &dyn MylifePluginRuntime = TestPlugin::runtime();
    let meta = runtime.metadata();

    let mut expected = TestMetadata::new(
        "plugin-name",
        Some("plugin description"),
        PluginUsage::Logic,
    );

    expected.add_state("stateRange", Some("state description"), Type::Range(0..=42));
    expected.add_state("stateText", Some("state description"), Type::Text);
    expected.add_state("stateFloat", Some("state description"), Type::Float);
    expected.add_state("stateBool", Some("state description"), Type::Bool);
    expected.add_state(
        "stateEnum",
        Some("state description"),
        Type::enum_of(["one", "two", "three"]),
    );
    expected.add_state("stateDatetime", Some("state description"), Type::Datetime);
    expected.add_action(
        "actionEnum",
        Some("action description"),
        Type::enum_of(["one", "two", "three"]),
    );
    expected.add_action("actionDatetime", Some("action description"), Type::Datetime);

    assert_eq!(TestMetadata::from_metadata(meta), expected);
}

/// A plugin reads the type a member is declared with without an instance,
/// which is what lets a component check a config against it from `init`.
#[test]
fn test_declared_types() {
    assert_eq!(TestPlugin::state_type("stateRange"), &Type::Range(0..=42));
    assert_eq!(
        TestPlugin::state_type("stateEnum"),
        &Type::enum_of(["one", "two", "three"])
    );
    assert_eq!(
        TestPlugin::action_type("actionEnum"),
        TestPlugin::state_type("stateEnum")
    );
}

/// The declaration spells its values in whatever order reads best; what the
/// plugin publishes is the sorted one, so a project holding the same type
/// compares equal to it whichever side wrote it.
#[test]
fn test_declared_enum_is_published_sorted() {
    assert_eq!(
        TestPlugin::state_type("stateEnum").to_string(),
        "enum{one,three,two}"
    );
}

/// The runtime is built on the first call and kept, so the dispatch table and
/// the metadata are not rebuilt for every caller that asks.
#[test]
fn test_runtime_is_built_once() {
    assert!(Arc::ptr_eq(
        TestPlugin::runtime().metadata(),
        TestPlugin::runtime().metadata()
    ));
}

#[test]
#[should_panic(expected = "declares no State 'stateMissing'")]
fn test_unknown_state_type() {
    TestPlugin::state_type("stateMissing");
}

/// The two accessors do not reach into each other, so asking for the wrong
/// kind fails instead of handing back the other member's type.
#[test]
#[should_panic(expected = "declares no State 'actionEnum'")]
fn test_wrong_member_kind() {
    TestPlugin::state_type("actionEnum");
}
