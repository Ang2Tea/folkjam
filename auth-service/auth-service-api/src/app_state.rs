use std::error::Error;

use auth_service_core::{
    application::Service,
    contracts::usecases::{LoginUsecase, RefreshTokensUsecase, RegistrationUsecase},
    infrastructure::{
        argon2_hasher::Argon2Hasher, diesel_repositories::DieselRepository,
        in_memory_repository::InMemoryRefreshRepository, token_service::TokenService,
    },
};

use crate::app_config::AppConfig;

#[derive(Clone)]
pub struct AppStateTemplate<RU, LU, RTU>
where
    RU: RegistrationUsecase,
    LU: LoginUsecase,
    RTU: RefreshTokensUsecase,
{
    pub registration_usecase: RU,
    pub login_usecase: LU,
    pub refresh_tokens_usecase: RTU,
}

type FullService = Service<DieselRepository, Argon2Hasher, TokenService, InMemoryRefreshRepository>;

pub type AppState = AppStateTemplate<FullService, FullService, FullService>;

impl AppState {
    pub fn try_new(config: &AppConfig) -> Result<Self, Box<dyn Error + Sync + Send>> {
        let diesel_repository = DieselRepository::try_new(&config.database_setting)?;

        let password_hasher = Argon2Hasher::try_new(&config.argon2_hasher_setting)?;

        let token_service = TokenService::new(&config.token_service_setting);

        let refresh_repository = InMemoryRefreshRepository::default();

        let service = Service::new(
            diesel_repository,
            password_hasher,
            token_service,
            refresh_repository,
        );

        Ok(Self {
            registration_usecase: service.clone(),
            login_usecase: service.clone(),
            refresh_tokens_usecase: service.clone(),
        })
    }
}
