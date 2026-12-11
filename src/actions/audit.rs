use laravel::model::create;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::models::{
    ApiKey, Attribute, AuditEvent, Environment, Flag, Invitation, Project, SavedGroup, SdkConnection, User, Webhook,
};

/// What an event is about, named as it is at the time.
pub struct Subject {
    pub kind: &'static str,
    pub id: u64,
    pub label: String,
}

/// A model an event can be about.
pub trait Audited {
    fn subject(&self) -> Subject;
}

macro_rules! audited {
    ($($model:ty => $kind:literal, $label:ident;)*) => {
        $(
            impl Audited for $model {
                fn subject(&self) -> Subject {
                    Subject {
                        kind: $kind,
                        id: self.id,
                        label: self.$label.clone(),
                    }
                }
            }
        )*
    };
}

audited! {
    Flag => "flag", key;
    Environment => "environment", key;
    Project => "project", key;
    SavedGroup => "saved_group", key;
    Attribute => "attribute", key;
    SdkConnection => "sdk_connection", name;
    ApiKey => "api_key", name;
    User => "user", name;
    Invitation => "invitation", email;
    Webhook => "webhook", name;
}

/// Records that `user` did `action` to `subject`. Call it after the write succeeds, inside its
/// transaction where it has one, so the event and the change commit or roll back together.
/// `details` never holds a secret, a token or a password hash.
pub async fn record(user: &User, action: &str, subject: &impl Audited, details: Value) -> laravel::Result<()> {
    let subject = subject.subject();

    create!(AuditEvent {
        user_id: Some(user.id),
        user_name: &user.name,
        action,
        subject_type: subject.kind,
        subject_id: subject.id,
        subject_label: subject.label,
        details,
        created_at: laravel::now().timestamp(),
    })
    .await?;

    Ok(())
}

/// The fields an update changed, as `{"field": {"from": …, "to": …}}`.
#[derive(Default)]
pub struct Changes(Map<String, Value>);

pub fn changes() -> Changes {
    Changes::default()
}

impl Changes {
    /// Adds the field only when the two values differ.
    pub fn field<T: Serialize + PartialEq>(mut self, name: &str, from: &T, to: &T) -> Self {
        if from != to {
            self.0
                .insert(name.to_owned(), serde_json::json!({ "from": from, "to": to }));
        }

        self
    }

    /// Adds a field as given, for a change that `field` would record too heavily, such as a long list.
    pub fn insert(mut self, name: &str, value: Value) -> Self {
        self.0.insert(name.to_owned(), value);

        self
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn into_value(self) -> Value {
        Value::Object(self.0)
    }
}
