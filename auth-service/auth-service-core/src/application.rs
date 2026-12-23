use jiff::Timestamp;
use uuid::Uuid;

use crate::{
    contracts::{
        dtos::{LoginRequest, RefreshRequest, RegisterRequest, TokenResponse},
        ports::{PasswordHasher, TokenService},
        usecases::{
            LoginError, LoginUsecase, RefreshTokensError, RefreshTokensUsecase, RegistrationError,
            RegistrationUsecase,
        },
    },
    entities::{
        refresh_token::RefreshToken,
        repositories::{RefreshRepository, UserRepository},
        user::User,
    },
};

#[derive(Clone)]
pub struct Service<UR, PH, TS, RR> {
    user_repository: UR,
    password_hasher: PH,
    token_service: TS,
    refresh_repository: RR,
}

impl<UR, PH, TS, RR> Service<UR, PH, TS, RR> {
    pub fn new(
        user_repository: UR,
        password_hasher: PH,
        token_service: TS,
        refresh_repository: RR,
    ) -> Self {
        Self {
            user_repository,
            password_hasher,
            token_service,
            refresh_repository,
        }
    }
}

impl<UR, PH, TS, RR> RegistrationUsecase for Service<UR, PH, TS, RR>
where
    UR: UserRepository,
    PH: PasswordHasher,
    TS: TokenService,
    RR: RefreshRepository,
{
    #[tracing::instrument(skip_all, fields(?input.email))]
    async fn register(&self, input: RegisterRequest) -> Result<TokenResponse, RegistrationError> {
        if self
            .user_repository
            .get_by_email(&input.email)
            .await
            .is_ok()
        {
            return Err(RegistrationError::EmailTaken(input.email));
        }

        let user_id = Uuid::new_v4();
        let password_hash = self.password_hasher.hash_password(&input.password).await?;

        let user = User::new(user_id, input.email, password_hash);

        self.user_repository.create(user).await?;

        let token_pair = self.token_service.issue_pair(user_id, None).await?;

        let refresh_token = RefreshToken {
            token_hash: token_pair.refresh_token.clone(),
            user_id: user_id,
            expires_at: token_pair.refresh_expires_at,
        };

        self.refresh_repository.insert(refresh_token).await?;

        Ok(token_pair)
    }
}

impl<UR, PH, TS, RR> LoginUsecase for Service<UR, PH, TS, RR>
where
    UR: UserRepository,
    PH: PasswordHasher,
    TS: TokenService,
    RR: RefreshRepository,
{
    #[tracing::instrument(skip_all, fields(?input.email))]
    async fn login(&self, input: LoginRequest) -> Result<TokenResponse, LoginError> {
        let user = self.user_repository.get_by_email(&input.email).await?;

        if !self
            .password_hasher
            .verify_password(&input.password, &user.password_hash)
            .await?
        {
            return Err(LoginError::IncorrectPassword);
        }

        let token_pair = self.token_service.issue_pair(user.id, None).await?;

        let refresh_token = RefreshToken {
            token_hash: token_pair.refresh_token.clone(),
            user_id: user.id,
            expires_at: token_pair.refresh_expires_at,
        };

        self.refresh_repository.insert(refresh_token).await?;

        Ok(token_pair)
    }
}

impl<UR, PH, TS, RR> RefreshTokensUsecase for Service<UR, PH, TS, RR>
where
    UR: UserRepository,
    PH: PasswordHasher,
    TS: TokenService,
    RR: RefreshRepository,
{
    #[tracing::instrument(skip_all)]
    async fn refresh(&self, input: RefreshRequest) -> Result<TokenResponse, RefreshTokensError> {
        let token = self
            .refresh_repository
            .find_by_hash(&input.refresh_token)
            .await?;

        self.refresh_repository.revoke(token.token_hash).await?;

        if token.expires_at <= Timestamp::now() {
            return Err(RefreshTokensError::TokenExpired);
        }

        let token_pair = self.token_service.issue_pair(token.user_id, None).await?;

        let refresh_token = RefreshToken {
            token_hash: token_pair.refresh_token.clone(),
            user_id: token.user_id,
            expires_at: token_pair.refresh_expires_at,
        };

        self.refresh_repository.insert(refresh_token).await?;

        Ok(token_pair)
    }
}
