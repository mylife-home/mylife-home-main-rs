use std::{collections::HashMap, io};

use common::{
    bus::rpc::{RpcHandle, RpcServiceAddError, RpcServiceRemoveError},
    instance_info,
    utils::{actors::CallError, config},
};
use kameo::{message, prelude::*};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::{fs, process::Command};

use crate::{
    bindings::{BindingConfig, BindingKey},
    components::ComponentConfig,
};

use common::utils::actors::{ActorHandle, HandleLookupError, SpawnedActor, SpawnedActors};

mod rpc_services;

const STORE_NAME: &str = "store";

/// Where the store file lives, and what has to happen for a write to outlive a
/// reboot.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
enum StoreConfig {
    /// A plain file on a writable filesystem.
    Fs { path: String },
    /// A file in the Alpine diskless overlay, which is a tmpfs rebuilt at every
    /// boot, so each write is followed by an `lbu commit`.
    Lbu { path: String },
}

/// Client access to the store actor
#[derive(Debug, Clone)]
pub struct StoreHandle(ActorHandle<Store>);

impl StoreHandle {
    /// Create a new access
    pub fn new() -> Result<Self, HandleLookupError> {
        Ok(Self(ActorHandle::from_name(STORE_NAME)?))
    }

    fn from_actor_ref(actor_ref: ActorRef<Store>) -> Self {
        Self(ActorHandle::from_ref(actor_ref, STORE_NAME))
    }

    /// Set a component in the store
    pub async fn component_set(&self, component: ComponentConfig) -> Result<(), CallError> {
        self.0.call(ComponentSet(component)).await
    }

    /// Clear (remove) a component in the store
    pub async fn component_clear(&self, id: &str) -> Result<(), CallError> {
        self.0.call(ComponentClear(id.to_owned())).await
    }

    /// List the components in the store
    pub async fn component_list(&self) -> Result<Vec<ComponentConfig>, CallError> {
        self.0.call(ComponentList).await
    }

    /// Set a binding in the store
    pub async fn binding_set(&self, binding: BindingConfig) -> Result<(), CallError> {
        self.0.call(BindingSet(binding)).await
    }

    /// Clear (remove) a binding in the store
    pub async fn binding_clear(&self, binding: BindingConfig) -> Result<(), CallError> {
        self.0.call(BindingClear(binding)).await
    }

    /// List the bindings in the store
    pub async fn binding_list(&self) -> Result<Vec<BindingConfig>, CallError> {
        self.0.call(BindingList).await
    }

    /// Save the store
    pub async fn save(&self) -> Result<(), CallError<SaveError>> {
        self.0.call(Save).await
    }
}

pub async fn init_actor(actors: &mut SpawnedActors) {
    let config = config::section::<StoreConfig>("store");

    let (store, _) = SpawnedActor::start::<Store>(config).await;

    store.register(STORE_NAME);

    actors.add(store);
}

#[derive(Debug)]
struct Store {
    path: String,
    lbu: bool,
    rpc: RpcHandle,
    components: HashMap<String, ComponentConfig>,
    bindings: HashMap<BindingKey, BindingConfig>,
}

#[derive(Debug, Error)]
enum StoreActorError {
    #[error("Failed to lookup actor handle: {0}")]
    HandleLookup(#[from] HandleLookupError),
    #[error("Failed to add rpc service: {0}")]
    RpcServiceAdd(#[from] CallError<RpcServiceAddError>),
    #[error("Failed to remove rpc service: {0}")]
    RpcServiceRemove(#[from] CallError<RpcServiceRemoveError>),
    #[error("Failed to load store: {0}")]
    Load(#[from] LoadError),
}

impl Actor for Store {
    type Args = StoreConfig;
    type Error = StoreActorError;

    async fn on_start(config: Self::Args, actor_ref: ActorRef<Self>) -> Result<Self, Self::Error> {
        let instance_info = instance_info::InstanceInfoProviderHandle::new_safe();

        let (path, lbu) = match config {
            StoreConfig::Fs { path } => (path, false),
            StoreConfig::Lbu { path } => (path, true),
        };

        let mut _self = Self {
            path,
            lbu,
            rpc: RpcHandle::new()?,
            components: HashMap::new(),
            bindings: HashMap::new(),
        };

        _self.load().await?;

        let self_handle = StoreHandle::from_actor_ref(actor_ref);

        _self
            .rpc
            .register_service(
                "store.save",
                rpc_services::SaveRpcService::new(self_handle.clone()),
            )
            .await?;

        instance_info.add_capability("store-api");

        Ok(_self)
    }

    async fn on_stop(
        &mut self,
        _actor_ref: WeakActorRef<Self>,
        _reason: ActorStopReason,
    ) -> Result<(), Self::Error> {
        self.components.clear();
        self.bindings.clear();

        self.rpc.unregister_service("store.save").await?;

        Ok(())
    }
}

#[derive(Debug)]
pub struct ComponentSet(ComponentConfig);

impl message::Message<ComponentSet> for Store {
    type Reply = ();

    async fn handle(
        &mut self,
        msg: ComponentSet,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.set_component(msg.0);
    }
}

impl Store {
    fn set_component(&mut self, config: ComponentConfig) {
        let id = config.id.clone();
        self.components.insert(id, config);
    }
}

#[derive(Debug)]
pub struct ComponentClear(String);

impl message::Message<ComponentClear> for Store {
    type Reply = ();

    async fn handle(
        &mut self,
        msg: ComponentClear,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.components.remove(&msg.0);
    }
}

#[derive(Debug)]
pub struct ComponentList;

impl message::Message<ComponentList> for Store {
    type Reply = Vec<ComponentConfig>;

    async fn handle(
        &mut self,
        _msg: ComponentList,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.components.values().cloned().collect()
    }
}

#[derive(Debug)]
pub struct BindingSet(BindingConfig);

impl message::Message<BindingSet> for Store {
    type Reply = ();

    async fn handle(
        &mut self,
        msg: BindingSet,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.set_binding(msg.0);
    }
}

impl Store {
    fn set_binding(&mut self, config: BindingConfig) {
        let id = config.clone().into();
        self.bindings.insert(id, config);
    }
}

#[derive(Debug)]
pub struct BindingClear(BindingConfig);

impl message::Message<BindingClear> for Store {
    type Reply = ();

    async fn handle(
        &mut self,
        msg: BindingClear,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.bindings.remove(&msg.0.into());
    }
}

#[derive(Debug)]
pub struct BindingList;

impl message::Message<BindingList> for Store {
    type Reply = Vec<BindingConfig>;

    async fn handle(
        &mut self,
        _msg: BindingList,
        _ctx: &mut Context<Self, Self::Reply>,
    ) -> Self::Reply {
        self.bindings.values().cloned().collect()
    }
}

#[derive(Debug)]
pub struct Save;

impl message::Message<Save> for Store {
    type Reply = Result<(), SaveError>;

    async fn handle(&mut self, _msg: Save, _ctx: &mut Context<Self, Self::Reply>) -> Self::Reply {
        self.save().await
    }
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("got io error while loading store: {0}")]
    Io(#[from] io::Error),
    #[error("got deserialization error while loading store: {0}")]
    Deserialization(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("got io error while saving store: {0}")]
    Io(#[from] io::Error),
    #[error("got serialization error while saving store: {0}")]
    Deserialization(#[from] serde_json::Error),
    #[error("lbu commit failed: {0}")]
    LbuCommit(String),
}

impl Store {
    async fn load(&mut self) -> Result<(), LoadError> {
        let content = fs::read_to_string(&self.path).await?;
        let items: Vec<FileItem> = serde_json::from_str(&content)?;

        for item in items {
            match item {
                FileItem::Binding(config) => self.set_binding(config),
                FileItem::Component(config) => self.set_component(config),
            }
        }

        Ok(())
    }

    async fn save(&self) -> Result<(), SaveError> {
        let mut items = Vec::with_capacity(self.bindings.len() + self.components.len());

        for config in self.bindings.values() {
            items.push(FileItemRef::Binding(config));
        }

        for config in self.components.values() {
            items.push(FileItemRef::Component(config));
        }

        let content = serde_json::to_string_pretty(&items)?;

        fs::write(&self.path, content).await?;

        if self.lbu {
            Self::lbu_commit().await?;
        }

        Ok(())
    }

    /// Packs the diskless overlay onto the boot media. The failure is returned
    /// rather than logged: until it succeeds the save exists only in tmpfs, and
    /// nothing else would report that it is about to be lost.
    async fn lbu_commit() -> Result<(), SaveError> {
        let output = Command::new("lbu")
            .args(["commit", "-d"])
            .output()
            .await
            .map_err(|error| SaveError::LbuCommit(error.to_string()))?;

        if !output.status.success() {
            let message = if output.stderr.is_empty() {
                &output.stdout
            } else {
                &output.stderr
            };

            return Err(SaveError::LbuCommit(
                String::from_utf8_lossy(message).trim().to_owned(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "config", rename_all = "kebab-case")]
enum FileItem {
    Binding(BindingConfig),
    Component(ComponentConfig),
}

/// Serialization version of FileItem which capture items by ref to avoid to copy
#[derive(Serialize)]
#[serde(tag = "type", content = "config", rename_all = "kebab-case")]
enum FileItemRef<'a> {
    Binding(&'a BindingConfig),
    Component(&'a ComponentConfig),
}
