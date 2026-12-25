use laravel::db;
use laravel::validation::InvalidInput;

pub mod api_keys;
pub mod attributes;
pub mod audit_events;
pub mod dashboard;
pub mod environments;
pub mod evaluations;
pub mod flags;
pub mod invitation_acceptances;
pub mod invitations;
pub mod projects;
pub mod saved_groups;
pub mod sdk_connections;
pub mod sdk_payloads;
pub mod sdk_streams;
pub mod session;
pub mod users;
pub mod webhooks;

/// The form error for a key that another request saved after the `unique` rule found it free. Any
/// other error stays as it is.
pub fn key_taken(error: laravel::Error) -> laravel::Error {
    if db::is_unique_violation(&error) {
        return InvalidInput::new()
            .with("key", "The key has already been taken.")
            .into();
    }

    error
}
