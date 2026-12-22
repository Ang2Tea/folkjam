use diesel::prelude::*;

use crate::entities::user;

#[derive(Debug, Clone, Identifiable, HasQuery)]
#[diesel(table_name = crate::infrastructure::diesel_repositories::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: uuid::Uuid,
    pub email: String,
    pub password_hash: String,
}

impl From<User> for user::User {
    fn from(value: User) -> Self {
        Self {
            id: value.id,
            email: value.email,
            password_hash: value.password_hash,
        }
    }
}

#[derive(Insertable)]
#[diesel(table_name = crate::infrastructure::diesel_repositories::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewUser<'a> {
    pub id: &'a uuid::Uuid,
    pub email: &'a str,
    pub password_hash: &'a str,
}
