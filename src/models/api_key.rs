use laravel::auth::{Authenticatable, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::{Environment, Project, User};

/// A backend's credential for one environment's flag values, or one project's there. The table
/// keeps only the secret's hash and first characters: the secret itself exists once, when it's
/// issued.
#[model]
pub struct ApiKey {
    pub id: u64,
    pub environment_id: u64,
    /// `None` evaluates every flag.
    pub project_id: Option<u64>,
    pub name: String,
    pub prefix: String,
    #[serde(skip)]
    pub secret_hash: String,
    /// The newest request counted, `None` before the first.
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Environment>,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
}

impl ApiKey {
    /// Creates a key and returns it with its secret, which nothing stores.
    pub async fn issue(
        environment: &Environment,
        project: Option<&Project>,
        name: &str,
    ) -> laravel::Result<(Self, String)> {
        let secret = new_secret();

        let key = create!(ApiKey {
            environment,
            project_id: project.map(|project| project.id),
            name,
            prefix: prefix(&secret),
            secret_hash: hash(&secret),
        })
        .await?;

        Ok((key, secret))
    }

    pub async fn find_by_secret(secret: &str) -> laravel::Result<Option<Self>> {
        ApiKey::first_where(ApiKey::secret_hash.eq(hash(secret))).await
    }
}

/// A backend signs in with its secret on every request, through the `ApiKeys` guard, so a key has
/// no password and no remember token.
impl Authenticatable for ApiKey {
    type Id = u64;

    fn auth_id(&self) -> u64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// Only admins issue and revoke secret keys.
pub struct ApiKeyPolicy;

#[policy]
impl ApiKeyPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _key: &ApiKey) -> bool {
        user.is_admin()
    }
}

fn new_secret() -> String {
    format!("sk_{}", str::random(40))
}

fn prefix(secret: &str) -> String {
    secret.chars().take(8).collect()
}

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret))
}

#[factory(ApiKey)]
pub struct ApiKeyFactory;

impl ApiKeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApiKey> {
        let secret = new_secret();

        create!(ApiKey {
            name: fake.company(),
            environment: Environment::factory(),
            prefix: prefix(&secret),
            secret_hash: hash(&secret),
        })
    }
}
