use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    address::AddressError,
    message::{Mailbox, header::ContentType},
    transport::smtp::{self, authentication::Credentials},
};
use thiserror::Error;

use super::channels::Channel;

/// The port a server reads as TLS from the first byte. Every other port is
/// taken to speak plain SMTP and to upgrade with STARTTLS.
const IMPLICIT_TLS_PORT: i64 = 465;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("'{address}' is not a mail address: {source}")]
    Address {
        address: String,
        #[source]
        source: AddressError,
    },

    #[error("the channel has no recipient")]
    NoRecipient,

    #[error("could not set up a mail channel on '{server}': {source}")]
    Transport {
        server: String,
        #[source]
        source: smtp::Error,
    },
}

/// A channel that mails each notification it is given.
#[derive(Debug)]
pub struct MailChannel {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    to: Vec<Mailbox>,
}

impl MailChannel {
    /// `to` is the recipients as the config holds them, separated by `;`.
    pub fn new(
        server: &str,
        port: i64,
        user: &str,
        password: &str,
        from: &str,
        to: &str,
    ) -> Result<Self, MailError> {
        let from = mailbox(from)?;

        let to = to
            .split(';')
            .map(str::trim)
            .filter(|recipient| !recipient.is_empty())
            .map(mailbox)
            .collect::<Result<Vec<Mailbox>, MailError>>()?;

        if to.is_empty() {
            return Err(MailError::NoRecipient);
        }

        let builder = if port == IMPLICIT_TLS_PORT {
            AsyncSmtpTransport::<Tokio1Executor>::relay(server)
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(server)
        };

        let transport = builder
            .map_err(|source| MailError::Transport {
                server: server.to_owned(),
                source,
            })?
            .port(port as u16)
            .credentials(Credentials::new(user.to_owned(), password.to_owned()))
            .build();

        Ok(Self {
            transport,
            from,
            to,
        })
    }

    fn compose(&self, title: &str, text: &str) -> Result<Message, lettre::error::Error> {
        let mut message = Message::builder()
            .from(self.from.clone())
            .subject(title)
            .header(ContentType::TEXT_HTML);

        for recipient in &self.to {
            message = message.to(recipient.clone());
        }

        message.body(body(text))
    }
}

impl Channel for MailChannel {
    /// Mails the notification on a task of its own, so a component is not held
    /// up by a server that answers slowly or not at all.
    fn send(&self, title: &str, text: &str) {
        let message = match self.compose(title, text) {
            Ok(message) => message,
            Err(error) => {
                tracing::error!(%error, "cannot compose the notification mail");
                return;
            }
        };

        let transport = self.transport.clone();
        let from = self.from.to_string();

        tokio::spawn(async move {
            match transport.send(message).await {
                Ok(_) => tracing::info!(%from, "notification mail sent"),
                Err(error) => tracing::error!(%error, %from, "cannot send the notification mail"),
            }
        });
    }
}

fn mailbox(address: &str) -> Result<Mailbox, MailError> {
    address.parse().map_err(|source| MailError::Address {
        address: address.to_owned(),
        source,
    })
}

/// The notification as the mail carries it.
fn body(text: &str) -> String {
    format!(
        r#"
  <!DOCTYPE html>
  <html style="color:#4da6ff; font-family: -apple-system,BlinkMacSystemFont, Segoe UI, Roboto, Helvetica Neue, Arial, Noto Sans, Liberation Sans, sans-serif, Apple Color Emoji, Segoe UI Emoji, Segoe UI Symbol, Noto Color Emoji ;">
    <body>
      <p style="border: solid; border-color:#4da6ff; border-width: 1px; padding: 12px; margin: 12px;">
        {}
      </p>
    </body>
  </html>
"#,
        escape(text)
    )
}

/// The text as HTML can carry it, so a notification saying `a < b` reads that
/// way rather than losing the rest of the line to a tag that never closes.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&#34;"),
            '\'' => escaped.push_str("&#39;"),
            '\0' => escaped.push('\u{fffd}'),
            character => escaped.push(character),
        }
    }

    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_escapes_what_html_would_otherwise_read_as_markup() {
        assert_eq!(
            escape(r#"<b>a & b</b> "x" 'y'"#),
            "&lt;b&gt;a &amp; b&lt;/b&gt; &#34;x&#34; &#39;y&#39;"
        );

        assert_eq!(escape("rien à signaler"), "rien à signaler");
    }

    #[test]
    fn the_body_carries_the_text_escaped() {
        let body = body("a < b");

        assert!(body.contains("a &lt; b"), "{body}");
        assert!(body.contains("<!DOCTYPE html>"), "{body}");
    }

    #[tokio::test]
    async fn it_reads_the_recipients_off_one_config() {
        let channel = MailChannel::new(
            "smtp.example.com",
            587,
            "user",
            "pass",
            "from@example.com",
            "one@example.com; two@example.com",
        )
        .expect("a valid channel");

        assert_eq!(channel.to.len(), 2);
        assert_eq!(channel.to[1].email.to_string(), "two@example.com");
    }

    #[tokio::test]
    async fn a_channel_with_nowhere_to_send_refuses_to_start() {
        let error = MailChannel::new(
            "smtp.example.com",
            587,
            "user",
            "pass",
            "from@example.com",
            " ; ",
        )
        .expect_err("a channel with no recipient");

        assert_eq!(error.to_string(), "the channel has no recipient");
    }

    #[tokio::test]
    async fn an_address_that_does_not_read_refuses_to_start() {
        let error = MailChannel::new(
            "smtp.example.com",
            587,
            "user",
            "pass",
            "not an address",
            "to@example.com",
        )
        .expect_err("an address that does not read");

        assert!(
            error
                .to_string()
                .starts_with("'not an address' is not a mail address"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn a_composed_mail_reaches_every_recipient() {
        let channel = MailChannel::new(
            "smtp.example.com",
            587,
            "user",
            "pass",
            "from@example.com",
            "one@example.com;two@example.com",
        )
        .expect("a valid channel");

        let message = channel.compose("title", "text").expect("a valid message");
        let raw = String::from_utf8(message.formatted()).expect("a readable mail");

        assert!(raw.contains("Subject: title"), "{raw}");
        assert!(raw.contains("one@example.com"), "{raw}");
        assert!(raw.contains("two@example.com"), "{raw}");
        assert!(raw.contains("text/html"), "{raw}");
    }
}
