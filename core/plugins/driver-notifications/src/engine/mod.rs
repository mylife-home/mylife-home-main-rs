/// Where a notification is sent. The module name is part of what a call
/// means, so a plugin writes `channels::send` rather than `engine::send`.
pub mod channels;

mod mail;

pub use mail::{MailChannel, MailError};
