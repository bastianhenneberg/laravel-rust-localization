// The application's user model the documentation's examples share.
#[laravel::model::model]
#[derive(laravel::auth::Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: laravel::hash::PasswordHash,
    pub locale: Option<String>,
    #[serde(skip)]
    pub remember_token: Option<laravel::auth::RememberToken>,
}
