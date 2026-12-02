use laravel::mail::{Email, Mailable, SentMessage, Transport};
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message as LettreMessage, Tokio1Executor};

#[derive(Mailable)]
#[mail(subject = "You were mentioned in #{room_name}")]
pub struct MentionNotification {
    pub recipient_name: String,
    pub sender_name: String,
    pub room_name: String,
    pub body: String,
}

#[derive(Clone)]
pub struct MaildevConfig {
    pub host: String,
    pub port: u16,
}

pub struct MaildevTransport {
    pub host: String,
    pub port: u16,
}

impl Transport for MaildevTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let from: Mailbox = email
            .from()
            .to_string()
            .parse()
            .map_err(|err| laravel::Error::msg(format!("invalid from address: {err}")))?;

        let mut builder = LettreMessage::builder().from(from).subject(email.subject());

        for recipient in email.to() {
            let mailbox: Mailbox = recipient
                .to_string()
                .parse()
                .map_err(|err| laravel::Error::msg(format!("invalid to address: {err}")))?;
            builder = builder.to(mailbox);
        }

        let message = match (email.html(), email.text()) {
            (Some(html), Some(text)) => builder.multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::plain(text.to_string()))
                    .singlepart(SinglePart::html(html.to_string())),
            ),
            (Some(html), None) => builder.singlepart(SinglePart::html(html.to_string())),
            (None, Some(text)) => builder.singlepart(SinglePart::plain(text.to_string())),
            (None, None) => builder.body(String::new()),
        }
        .map_err(|err| laravel::Error::msg(format!("failed to build email: {err}")))?;

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&self.host)
            .port(self.port)
            .build();

        mailer
            .send(message)
            .await
            .map_err(|err| laravel::Error::msg(format!("failed to send via maildev: {err}")))?;

        Ok(SentMessage::new(format!(
            "maildev-{}",
            laravel::now().timestamp().as_second()
        )))
    }
}
