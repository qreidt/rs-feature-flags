use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};

use super::FitsValueType;
use crate::actions::revisions;
use crate::models::{Flag, FlagPolicy, User};

#[laravel::input]
pub struct EditDefaultValue {
    pub default_value: Option<String>,
}

impl ValidatesRequest for EditDefaultValue {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let flag: Flag = request.model("flag").await?;

        request.can(FlagPolicy::update, &flag).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let flag: Flag = request.model("flag").await?;

        Ok(rules.field("default_value", [Rule::custom(FitsValueType(Some(flag.value_type)))]))
    }
}

/// The default value is behavior, so a new one goes to the flag's draft. An unchanged one opens
/// nothing.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    Valid(input): Valid<EditDefaultValue>,
) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = flag.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", flag.value_type.expected()));
    };

    db::transaction(async |_| {
        if revisions::current(&flag).await?.default_value != default_value {
            let mut draft = revisions::draft(&flag, &user).await?;
            update!(draft { default_value }).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(super::show, &flag))
}
