# Plan: Bucket users into rollouts during evaluation

CQR-221. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. `evaluate` and its fixture exist since CQR-214, and
CQR-220 stores the percentage and the hash attribute. This cycle hashes users into
buckets and lets a rule's rollout decide who among its matching users gets the value.

## What changes

| Area               | Today                                              | After this cycle                                          |
|--------------------|----------------------------------------------------|-----------------------------------------------------------|
| `FlagDefinition`   | `enabled`, `default_value`, `rules`                | Plus `key`, the bucket's seed                             |
| `RuleDefinition`   | `id`, `conditions`, `value`                        | Plus `rollout: Option<Rollout>`, `null` or absent for none |
| `evaluate`         | The first rule whose conditions all match wins     | The first rule whose conditions match and whose rollout takes the user wins |
| `bucket`           | None                                               | Public, `0..=9_999` from the flag key and a value's text  |
| `definition`       | Builds rules from conditions and value             | Passes the flag key and each rule's rollout               |
| Fixtures           | `evaluation-cases.json`, 50 cases                  | Every case gets a `key`, plus rollout cases. A new `bucket-cases.json` |

## Approach

### 1. The bucket

`src/evaluation.rs` gains:

```rust
/// A user's place from 0 to 9,999 in every rollout of a flag. Feature 5's SDK ports it and
/// runs `tests/fixtures/bucket-cases.json`.
pub fn bucket(flag_key: &str, value: &str) -> u32 {
    let first = fnv1a32(format!("{flag_key}:{value}").as_bytes());

    fnv1a32(first.to_string().as_bytes()) % 10_000
}

fn fnv1a32(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(2_166_136_261, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619))
}
```

- `wrapping_mul` is FNV's multiplication modulo 2^32, as JavaScript's `Math.imul(..) >>> 0`
  is in the port that produced the spec's numbers.
- `first.to_string()` prints the unsigned decimal, as `String(first)` does there.

`tests/fixtures/bucket-cases.json` holds `{ "key", "value", "bucket" }` cases, all
computed with the JavaScript port in the spec:

| Key                 | Values and buckets                                                       |
|---------------------|--------------------------------------------------------------------------|
| `checkout-redesign` | `u_8121` 102, `u_2077` 2822, `u_1` 3171, `u_1842` 5000, `u_5310` 7866, `42` 3334, `true` 3149, `acme` 9452, the empty text 2258, `joão` 156 |
| `new-onboarding`    | `u_1` 2846, `u_8121` 3780                                                 |
| `dark-mode`         | `42` 2048                                                                 |

`joão` checks UTF-8 bytes, the empty text checks that only the key and `:` get hashed,
and the other keys check that the key seeds the bucket. `value` is always the text,
since `bucket` takes text and `evaluate` turns numbers and booleans into it.

### 2. Rollouts in `evaluate`

```rust
pub struct FlagDefinition {
    /// Seeds every bucket, so a user keeps theirs in each environment and rule.
    pub key: String,
    ...
}

pub struct RuleDefinition {
    ...
    /// `None` serves every user who matches the conditions.
    #[serde(default)]
    pub rollout: Option<Rollout>,
}

pub struct Rollout {
    pub percentage: u32,
    pub hash_attribute: String,
}
```

`evaluate`'s `find` gains the rollout after the conditions:

```rust
.find(|rule| {
    rule.conditions.iter().all(|condition| matches(condition, attributes))
        && rule.rollout.as_ref().is_none_or(|rollout| takes(rollout, &flag.key, attributes))
})
```

```rust
/// A missing or `null` hash attribute, an array or an object has no bucket, so the
/// user is never in.
fn takes(rollout: &Rollout, flag_key: &str, attributes: &Map<String, Value>) -> bool {
    attributes
        .get(&rollout.hash_attribute)
        .and_then(text)
        .is_some_and(|value| bucket(flag_key, &value) < rollout.percentage.saturating_mul(100))
}
```

- `text` is the function conditions use, so `42` hashes as `"42"` and `true` as
  `"true"`, per decision 6.
- `percentage` is `u32` in the definition. `saturating_mul` keeps a stray large number
  from overflowing: anything over 100 serves everyone, as 100 does.
- `Evaluation` and `Reason` don't change.

`definition` in `flags/evaluations.rs` passes `flag.key.clone()` and maps each rule's
`rollout_percentage` into a `Rollout` with its `hash_attribute`. A negative percentage
can't come from the form CQR-222 adds; `u32::try_from` turns one into 0, a paused
rollout, rather than no rollout.

### 3. Fixture cases

Every existing case in `evaluation-cases.json` gets `"key": "checkout-redesign"` as its
flag's first field. New cases, all with that key and the buckets above:

| Case                                                     | Rollout             | Attributes                                   | Expected          |
|----------------------------------------------------------|---------------------|----------------------------------------------|-------------------|
| 0% serves nobody, not even bucket 102                     | 0%                  | `id: u_8121`                                 | default           |
| 100% serves everyone, even bucket 7866                    | 100%                | `id: u_5310`                                 | rule              |
| a user inside the rollout gets the rule's value           | 25%                 | `id: u_8121` (102)                           | rule              |
| a user outside the rollout gets the default               | 25%                 | `id: u_2077` (2822)                          | default           |
| a user outside falls through to the next rule             | 25%, then a rule with no rollout | `id: u_1` (3171)                | the second rule   |
| a user keeps their bucket in the next rollout rule        | 25%, then 40%       | `id: u_1` (3171)                             | the second rule   |
| bucket 5000 is outside 50%                                | 50%                 | `id: u_1842`                                 | default           |
| bucket 5000 is inside 51%                                 | 51%                 | `id: u_1842`                                 | rule              |
| conditions are checked before the rollout                 | 100%, `country is BR` | `id: u_8121, country: PT`                  | default           |
| a missing hash attribute skips the rule, even at 100%     | 100%                | `country: BR`                                | default           |
| a `null` hash attribute skips the rule                    | 100%                | `id: null`                                   | default           |
| an array hash attribute skips the rule                    | 100%                | `id: ["u_8121"]`                             | default           |
| a numeric id is hashed as its text                        | 34%                 | `id: 42` (3334)                              | rule              |
| a boolean is hashed as `true`                             | 32%                 | `id: true` (3149)                            | rule              |
| a custom hash attribute picks the bucket                  | 10% by `company_id` | `id: u_2077` (2822), `company_id: u_8121` (102) | rule           |

The custom attribute case would be outside by `id`, so it fails if the attribute is
ignored. The two 5000 cases pin `<` against `<=`.

### 4. Tests

`tests/evaluation.rs`:

| Test                                          | Checks                                                     |
|-----------------------------------------------|------------------------------------------------------------|
| Every fixture case evaluates as expected      | Unchanged, now with the rollout cases                       |
| Every bucket case matches                     | `bucket(key, value)` for each line of `bucket-cases.json`   |
| A quarter rollout takes about a quarter       | `u_1` to `u_10000` through `evaluate` at 25%: 2,400 to 2,600 served the rule |
| Widening a rollout keeps everyone in          | Every id served at 25% is served at 50%, and 50% serves more |

`tests/evaluations.rs`, through `POST /flags/checkout-redesign/evaluations`:

| Test                                          | Checks                                                     |
|-----------------------------------------------|------------------------------------------------------------|
| A rollout rule serves only users in its share | The development `country is BR` rule at 25%: `u_8121` gets the rule, `u_2077` the default |
| A rule buckets by its own hash attribute      | The same rule at 10% by `company_id`: `company_id: u_8121` gets the rule |

These prove `definition` passes the key and the rollout from the database.

## Risks

- **The Rust hash disagrees with the JavaScript port.** The bucket cases catch it on
  the first run. `fnv1a32("a") = 3826002220` is FNV's published value and matches the
  port.
- **Feature 6's CQR-229 also changes `definition`.** It isn't started. Whichever lands
  second rebases on the other; this cycle keeps its change to the two new fields.
