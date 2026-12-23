use diesel::{dsl::insert_into, prelude::*};
use diesel_async::RunQueryDsl;

use crate::{
    entities::{repositories::UserRepository, user::User},
    errors::RepositoryError,
    infrastructure::diesel_repositories::{
        DieselRepository,
        models::{self, NewUser},
        schema::users,
    },
};

impl UserRepository for DieselRepository {
    #[tracing::instrument(skip_all, fields(?user.id, ?user.email))]
    async fn create(&self, user: User) -> Result<(), RepositoryError> {
        let conn = &mut self.get_conn().await?;

        let value = NewUser {
            id: &user.id,
            email: &user.email,
            password_hash: &user.password_hash,
        };

        insert_into(users::dsl::users)
            .values(&value)
            .execute(conn)
            .await
            .map_err(RepositoryError::from)?;

        Ok(())
    }

    #[tracing::instrument(skip(self))]
    async fn get_by_id(&self, id: &uuid::Uuid) -> Result<User, RepositoryError> {
        let conn = &mut self.get_conn().await?;

        let user = models::User::query()
            .filter(users::id.eq(id))
            .first(conn)
            .await
            .map_err(RepositoryError::from)?;

        Ok(User::from(user))
    }

    #[tracing::instrument(skip(self))]
    async fn get_by_email(&self, email: &str) -> Result<User, RepositoryError> {
        let conn = &mut self.get_conn().await?;

        let user = models::User::query()
            .filter(users::email.eq(email))
            .first(conn)
            .await
            .map_err(RepositoryError::from)?;

        Ok(User::from(user))
    }
}
