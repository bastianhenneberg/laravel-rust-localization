//! What a `MiniJinja` template asks about the language. Its texts come from Laravel's own `__` and `trans_choice`.

use laravel::view::minijinja::Environment;

use crate::locale::locale;

/// Adds `locale` and `dir`.
pub(crate) fn register(environment: &mut Environment<'static>) {
    environment.add_function("locale", || locale().tag());
    environment.add_function("dir", || locale().dir());
}
