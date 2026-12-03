use crate::runtime::MylifePluginRuntime;

use crate::MylifePlugin;

/// PluginRegistration is a compile-time registration entry for a plugin,
/// collected via `inventory` so plugins declare themselves without a central
/// list. It reaches the plugin's runtime descriptor, which that plugin
/// builds once and keeps.
pub struct PluginRegistration(fn() -> &'static dyn MylifePluginRuntime);

impl PluginRegistration {
    /// Creates a registration for the given plugin type. Use with
    /// `inventory::submit!` so the plugin is discovered at startup.
    pub const fn new<PluginType: MylifePlugin>() -> Self {
        PluginRegistration(|| PluginType::runtime())
    }

    /// The runtime descriptor of every registered plugin.
    pub fn runtimes() -> Vec<&'static dyn MylifePluginRuntime> {
        inventory::iter::<PluginRegistration>()
            .map(|item| (item.0)())
            .collect()
    }
}

inventory::collect!(PluginRegistration);
