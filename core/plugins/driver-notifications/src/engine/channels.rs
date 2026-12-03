use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

/// Somewhere a notification can be sent. A mail channel is the only one so
/// far, and a test stands one in to watch what a notification emits.
pub trait Channel: Send + Sync {
    fn send(&self, title: &str, text: &str);
}

/// The channels this module has running, by the key their config gives them.
///
/// A notification names the channel it emits on rather than holding one, so
/// the two components only ever meet through this. They are separate
/// components on the registry with no link between them, and either may be
/// added, removed or reconfigured while the other runs.
fn channels() -> &'static Mutex<HashMap<String, Arc<dyn Channel>>> {
    static CHANNELS: OnceLock<Mutex<HashMap<String, Arc<dyn Channel>>>> = OnceLock::new();

    CHANNELS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn register(key: &str, channel: Arc<dyn Channel>) {
    channels()
        .lock()
        .expect("the channels are poisoned")
        .insert(key.to_owned(), channel);
}

pub fn unregister(key: &str) {
    channels()
        .lock()
        .expect("the channels are poisoned")
        .remove(key);
}

/// Hand a notification to its channel. A key no channel answers to is a
/// mistake in the configuration rather than something to stop for, so it is
/// logged and the notification is dropped.
pub fn send(key: &str, title: &str, text: &str) {
    let channel = channels()
        .lock()
        .expect("the channels are poisoned")
        .get(key)
        .cloned();

    match channel {
        Some(channel) => channel.send(title, text),
        None => tracing::error!(channel = key, "no such channel"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex as StdMutex;

    use super::*;

    /// Whether a channel answers to this key, which is how a plugin test sees
    /// what its component registered and what it took away again.
    pub(crate) fn is_registered(key: &str) -> bool {
        channels()
            .lock()
            .expect("the channels are poisoned")
            .contains_key(key)
    }

    #[derive(Debug, Default)]
    struct Recorder(StdMutex<Vec<(String, String)>>);

    impl Channel for Recorder {
        fn send(&self, title: &str, text: &str) {
            self.0
                .lock()
                .expect("the recorder is poisoned")
                .push((title.to_owned(), text.to_owned()));
        }
    }

    #[test]
    fn a_channel_is_reachable_by_its_key_until_it_goes() {
        let recorder = Arc::new(Recorder::default());

        assert!(!is_registered("channels-test"));

        register("channels-test", recorder.clone());
        assert!(is_registered("channels-test"));

        send("channels-test", "title", "text");

        unregister("channels-test");
        assert!(!is_registered("channels-test"));

        // The channel is gone, so this one reaches nothing.
        send("channels-test", "late", "text");

        assert_eq!(
            *recorder.0.lock().expect("the recorder is poisoned"),
            vec![(String::from("title"), String::from("text"))]
        );
    }

    #[test]
    fn a_key_no_channel_answers_to_is_let_through() {
        send("channels-test-unknown", "title", "text");
    }
}
