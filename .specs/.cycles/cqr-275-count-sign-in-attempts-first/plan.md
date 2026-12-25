# Plan: Count sign-in attempts before checking the password

CQR-275. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One handler gets shorter, and two tests take a new message.

## Cause

`session::store` checks the limit, then the password, and counts a failure last. Checking a
password takes long enough on purpose that guesses sent together all pass the first step before
any of them is counted.

## Approach

`session::store` calls `.throttle(Limit::per_minute(5))` on `auth.attempt(..)`, and its own check,
hit and clear go away. The framework counts each attempt before the password check, in a
compare-and-swap on the cache store, and clears the count after a successful sign-in.

What else changes with it:

- **The message.** "Too many login attempts. Please try again in 12 seconds." replaces "Too many
  sign-in attempts. Try again in 12 seconds." Keeping the old text means adding a `lang` directory
  that has to ship with the app, for one sentence. The new one says the same.
- **IPv6.** The count is per email and client network. An IPv4 address counts as before. For IPv6
  it is the `/64` block, which one client usually has to itself, so changing address inside it no
  longer gives a fresh count.
- **The email.** Accents and spaces around it no longer give a fresh count either.

## Tests

- `guesses_at_once_stay_within_the_sign_in_limit` in `tests/concurrency.rs`, no longer ignored. It
  sends 50 guesses and expects 5 password checks.
- `five_failures_lock_the_sign_in_form` and `the_lockout_counts_the_email_in_any_case` in
  `tests/auth.rs` take the new message.
- `a_successful_sign_in_resets_the_failure_count` stays as it is.

## Docs

`architecture.md` gets the count's order and its key in the sign-in section. The lines that every
pull request in this set would edit wait for the last one, CQR-281: the cycle index, the
`cargo test` row, the "Seven bugs" gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **A correct password counts too, until it is accepted.** Six people behind one address signing in
  to the same account in the same moment could see the sixth refused. That is one email, so it is
  one person's account.
