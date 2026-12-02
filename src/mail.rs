use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "You were mentioned in #{room_name}")]
pub struct MentionNotification {
    pub recipient_name: String,
    pub sender_name: String,
    pub room_name: String,
    pub body: String,
}
