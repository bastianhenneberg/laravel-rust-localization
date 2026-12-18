# The README's examples, compiled

The README shows each example as you would write it. Here each one has what it needs around it to compile, in lines
starting with `#` that rustdoc hides: `cargo test --doc --all-features` compiles them, and `tests/readme.rs` checks
that both READMEs show the same code as these, the German one with its comments translated. The guide's examples, in
`docs/guide.md`, are compiled as part of the crate's documentation.

## Example 1 – Quick start: the provider

```rust,no_run
# use laravel_rust_localization::LocalizationExt;
# fn main() {
use laravel::Application;
use laravel_rust_localization::LocalizationExt;

Application::configure()
    .with_localization()
    // ...
# ;
# }
```

## Example 2 – Quick start: translating

```rust,no_run
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/doctests/user.rs"));
# fn show(user: User) {
use laravel_rust_localization::{trans, trans_with};

let title = trans("messages.welcome");
let greeting = trans_with("messages.greeting", [("name", user.name.as_str())]);
# }
# fn main() {}
```
