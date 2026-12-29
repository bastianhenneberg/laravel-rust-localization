# laravel-rust-localization

An open-source Laravel for Rust package: which language a request gets, and what pages need to know about it. Laravel
translates; nothing here does what `laravel::lang` can. The crate is meant to be read and reused by others, so it is held to library standards,
not application standards.

## Layout

- The crate is the repository root: `src/`, the German translation of Laravel's own messages in `lang/`,
  tests of the public API in `tests/` (applications in `tests/fixtures/`), inner workings in the
  modules' own tests.
- `src/groups.rs` reads translation groups for applications from before 0.9, and goes in 1.0.
- `js/` — what applications copy: the choice of a plural form in the browser, and the script that moves groups.
- `.agents/skills/` — agent skills (see Skills below).

## Commands

- Lint: `cargo clippy --all-targets --all-features --locked -- -D warnings`, and the core alone with
  `--no-default-features`
- Test: `cargo test --all-features --locked` and `cargo test --no-default-features --locked`
- Format: `cargo fmt --all`
- Docs: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`
- Package: `cargo package --locked` (builds the crate on its own, as crates.io will)
- Features: `scripts/check-features.sh` lints the library with every combination of them, as CI's job Features does.
- Dependencies: `cargo deny check`; `scripts/deny-like-ci.sh` runs it as CI does (needs Docker).
- CI's Rust: `scripts/rust-like-ci.sh` runs the Rust, Core alone and Features jobs with the Rust CI pins
  (`.github/rust-version`), in Docker; a newer clippy finds more than an older one. Run it on a clean checkout: `cargo
  package` refuses uncommitted changes.
- Oldest framework: CI's `laravel-rust minimum` job lints and tests with the oldest laravel-rust
  `Cargo.toml` allows.

Tests need no database, no `.env` and no server.

## Skills

Load the relevant skill under `.agents/skills/` (Claude Code finds them through `.claude/skills`;
`skills-lock.json` pins the ones installed with `npx skills add`):

- `writing-laravel-rust-apps` — locating the version-matched framework docs
  (`scripts/docs-path.mjs`), structure and Rust style. Never guess a Laravel for Rust API from
  Laravel for PHP.
- `validation-and-input`, `inertia-frontend`, `testing-laravel-rust-apps` — the framework parts
  this crate plugs into.
- `rust-best-practices` — general Rust: borrowing, errors, clippy, docs.

When skills disagree, the Laravel for Rust skills win for anything the framework covers.

## Rules for the crate

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) and the
  [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/). The public API reads
  like Laravel's: names say the effect, no boolean arguments, every public item documented.
- Lints live in `Cargo.toml` (the Pragmatic Rust Guidelines' set, plus: no `unsafe`, no
  `unwrap`/`expect`/`panic!`/`todo!` outside tests, no `#[allow]`); `lib.rs` adds `missing_docs`.
  Fix a lint rather than silencing it; when silencing is right, use `#[expect(.., reason = "..")]`.
- Own error type (`LocalizationError`), no panics in library code.
- Cargo features are additive and only forward to `laravel-rust/<feature>`.
- Every new dependency is justified (license, maintenance, why the framework doesn't cover it);
  `cargo deny check` stays green.
- No dead code, leftovers or comments that narrate the code; comments only for a non-obvious *why*.
- `lang/de.json` has every message of the framework; a test compares it with `laravel lang:publish`.
- Semver: anything public (types, functions, the Inertia props, configuration names) changes only
  in a new minor version while the crate is 0.x, with a `CHANGELOG.md` entry that says what an
  application does about it.
