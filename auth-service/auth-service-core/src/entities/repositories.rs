use uuid::Uuid;

use crate::{
    entities::{refresh_token::RefreshToken, user::User},
    errors::RepositoryError,
};

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn create(&self, user: User) -> impl Future<Output = Result<(), RepositoryError>>;
    fn get_by_id(&self, id: &Uuid) -> impl Future<Output = Result<User, RepositoryError>>;
    fn get_by_email(&self, email: &str) -> impl Future<Output = Result<User, RepositoryError>>;
}

pub trait RefreshRepository: Clone + Send + Sync + 'static {
    fn insert(&self, token: RefreshToken) -> impl Future<Output = Result<(), RepositoryError>>;
    fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> impl Future<Output = Result<RefreshToken, RepositoryError>>;
    fn revoke(&self, token_hash: String) -> impl Future<Output = Result<(), RepositoryError>>;
}
