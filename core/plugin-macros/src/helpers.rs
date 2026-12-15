use std::env;

use crate::attributes;
use core_plugin_runtime::metadata;
use proc_macro_error::abort_call_site;
use proc_macro2::TokenStream;

pub fn get_type(
    native_type: &syn::Type,
    provided_type: &Option<attributes::Type>,
) -> attributes::Type {
    let native_type_name = get_native_type_name(native_type);

    if let Some(provided_type) = provided_type {
        match provided_type.value() {
            metadata::Type::Range(range) => {
                if native_type_name != "i64" {
                    abort_call_site!("Expected i64, got '{}'", native_type_name);
                }

                if range.start() >= range.end() {
                    abort_call_site!("Expected min ({}) < max ({})", range.start(), range.end());
                }
            }
            metadata::Type::Text => {
                if native_type_name != "String" {
                    abort_call_site!("Expected String, got '{}'", native_type_name);
                }
            }
            metadata::Type::Float => {
                if native_type_name != "f64" {
                    abort_call_site!("Expected Float64, got '{}'", native_type_name);
                }
            }
            metadata::Type::Bool => {
                if native_type_name != "bool" {
                    abort_call_site!("Expected Bool, got '{}'", native_type_name);
                }
            }
            metadata::Type::Enum(vec) => {
                if native_type_name != "String" {
                    abort_call_site!("Expected String, got '{}'", native_type_name);
                }

                if vec.len() < 2 {
                    abort_call_site!("Expected at least 2 values in enum, got '{:?}'", vec);
                }
            }
            metadata::Type::Datetime => {
                if native_type_name != "DateTime" {
                    abort_call_site!("Expected DateTime, got '{}'", native_type_name);
                }
            }
        }

        provided_type.clone()
    } else {
        let typ = match native_type_name.as_str() {
            "f64" => metadata::Type::Float,
            "bool" => metadata::Type::Bool,
            "String" => metadata::Type::Text, // If only String default to Text (drop Enum)
            "DateTime" => metadata::Type::Datetime,
            unsupported => {
                abort_call_site!("Unable to deduce type with native type '{}'", unsupported)
            }
        };

        attributes::Type::new(typ)
    }
}

/// The last segment of the written type, with any generic arguments dropped,
/// so that `DateTime<Utc>` and `chrono::DateTime<Local>` both read `DateTime`.
/// The zone is the plugin's business; the bus carries the instant.
fn get_native_type_name(native_type: &syn::Type) -> String {
    if let syn::Type::Path(path) = native_type
        && let Some(segment) = path.path.segments.last()
    {
        return segment.ident.to_string();
    }

    abort_call_site!("Invalid type '{:?}'", native_type);
}

/// The module half of every plugin id this crate publishes, as
/// `<module>.<plugin>`. It is declared in the plugin crate's own manifest:
///
/// ```toml
/// [package.metadata.mylife-home]
/// module = "logic-base"
/// ```
///
/// so that the wire protocol, and with it every stored component config, does
/// not move when the package is renamed.
///
/// A proc macro expands inside the crate that calls it, so `CARGO_MANIFEST_DIR`
/// is that crate's directory, not this one's. Cargo rebuilds a crate when its
/// manifest changes, so editing the module takes effect.
pub fn read_module_name() -> String {
    let Ok(dir) = env::var("CARGO_MANIFEST_DIR") else {
        abort_call_site!("CARGO_MANIFEST_DIR is unset, so the plugin module cannot be read");
    };

    let path = std::path::Path::new(&dir).join("Cargo.toml");

    let manifest = match std::fs::read_to_string(&path) {
        Ok(manifest) => manifest,
        Err(error) => abort_call_site!("Could not read '{}': {}", path.display(), error),
    };

    let manifest: toml::Table = match manifest.parse() {
        Ok(manifest) => manifest,
        Err(error) => abort_call_site!("Could not parse '{}': {}", path.display(), error),
    };

    let module = manifest
        .get("package")
        .and_then(|package| package.get("metadata"))
        .and_then(|metadata| metadata.get("mylife-home"))
        .and_then(|section| section.get("module"))
        .and_then(|module| module.as_str());

    match module {
        Some(module) => String::from(module),
        None => abort_call_site!(
            "'{}' declares no plugin module, add: [package.metadata.mylife-home] module = \"...\"",
            path.display()
        ),
    }
}

pub fn make_plugin_name(name: &syn::Ident) -> String {
    use convert_case::{Case, Casing};
    name.to_string().to_case(Case::Kebab)
}

pub fn make_member_name(name: &syn::Ident) -> String {
    use convert_case::{Case, Casing};
    name.to_string().to_case(Case::Camel)
}

pub fn dump_output(output: &TokenStream) {
    if env::var("PRINT_MACRO_OUTPUT").is_err() {
        return;
    }

    println!("--------------- OUTPUT BEGIN ---------------");
    println!("{}", output);
    println!("--------------- OUTPUT END -----------------");
}
