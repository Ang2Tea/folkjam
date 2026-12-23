use std::sync::Arc;

use argon2::{
    Algorithm, Argon2, Error, Params, PasswordHash, PasswordHasher as _, PasswordVerifier as _,
    Version,
};

use crate::contracts::ports::{PasswordHasher, PasswordHasherError};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Argon2HasherError {
    #[error("cannot parse algorithm {0}")]
    ParseAlgorithm(String),

    #[error("cannot parse version {0}")]
    ParseVersion(u32),

    #[error("cannot parse params {0}")]
    ParseParams(String),

    #[error("papper too long; Papper len {0}")]
    SecretTooLong(usize),

    #[error("unknown error. {0}")]
    Other(String),
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Argon2HasherSetting {
    /// Секретный перец (pepper), хранится вне БД.
    pub pepper: String,
    /// "argon2d" | "argon2i" | "argon2id"
    pub algorithm: String,
    /// Версия Argon2, например 0x13 (19).
    pub version: u32,
    /// Память в KiB (m_cost).
    pub memory_cost: u32,
    /// Число итераций (t_cost).
    pub time_cost: u32,
    /// Параллелизм (p_cost).
    pub parallelism: u32,
    /// Длина выходного хеша в байтах (None = дефолт, 32).
    pub output_len: Option<usize>,
}

#[derive(Clone)]
pub struct Argon2Hasher {
    pepper: Arc<[u8]>,
    algorithm: Algorithm,
    version: Version,
    params: Params,
}

impl Argon2Hasher {
    pub fn try_new(setting: &Argon2HasherSetting) -> Result<Self, Argon2HasherError> {
        let algorithm = Algorithm::new(&setting.algorithm)
            .map_err(|_| Argon2HasherError::ParseAlgorithm(setting.algorithm.clone()))?;

        let version = Version::try_from(setting.version)
            .map_err(|_| Argon2HasherError::ParseVersion(setting.version))?;

        let params = Params::new(
            setting.memory_cost,
            setting.time_cost,
            setting.parallelism,
            setting.output_len,
        )
        .map_err(|e| Argon2HasherError::ParseParams(e.to_string()))?;

        let pepper: Arc<[u8]> = Arc::from(setting.pepper.clone().into_bytes());

        // Валидируем pepper сразу, чтобы не ловить ошибку на каждом hash.
        Argon2::new_with_secret(&pepper, algorithm, version, params.clone()).map_err(
            |e| match e {
                Error::SecretTooLong => Argon2HasherError::SecretTooLong(pepper.len()),
                _ => Argon2HasherError::Other(e.to_string()),
            },
        )?;

        Ok(Self {
            pepper,
            algorithm,
            version,
            params,
        })
    }

    fn create_argon2(&self) -> Result<Argon2<'_>, Argon2HasherError> {
        Argon2::new_with_secret(
            &self.pepper,
            self.algorithm,
            self.version,
            self.params.clone(),
        )
        .map_err(|e| match e {
            Error::SecretTooLong => Argon2HasherError::SecretTooLong(self.pepper.len()),
            _ => Argon2HasherError::Other(e.to_string()),
        })
    }
}

impl PasswordHasher for Argon2Hasher {
    #[tracing::instrument(skip_all)]
    async fn hash_password(&self, password: &str) -> Result<String, PasswordHasherError> {
        let password = password.to_owned();
        let this = self.clone();

        tokio::task::spawn_blocking(move || {
            let argon2 = this
                .create_argon2()
                .map_err(|e| PasswordHasherError::Other(e.to_string()))?;

            let hashed_password = argon2
                .hash_password(password.as_bytes())
                .map_err(|e| PasswordHasherError::Other(e.to_string()))?;

            Ok(hashed_password.to_string())
        })
        .await
        .map_err(|e| PasswordHasherError::Other(e.to_string()))?
    }

    #[tracing::instrument(skip_all)]
    async fn verify_password(
        &self,
        password: &str,
        hash: &str,
    ) -> Result<bool, PasswordHasherError> {
        let this = self.clone();
        let password = password.to_owned();
        let hash = hash.to_owned();

        tokio::task::spawn_blocking(move || {
            let argon2 = this
                .create_argon2()
                .map_err(|e| PasswordHasherError::Other(e.to_string()))?;

            let parsed_hash =
                PasswordHash::new(&hash).map_err(|e| PasswordHasherError::Other(e.to_string()))?;

            match argon2.verify_password(password.as_bytes(), &parsed_hash) {
                Ok(()) => Ok(true),
                Err(e) => match e {
                    argon2::password_hash::Error::PasswordInvalid => Ok(false),
                    _ => Err(PasswordHasherError::Other(e.to_string())),
                },
            }
        })
        .await
        .map_err(|e| PasswordHasherError::Other(e.to_string()))?
    }
}

#[cfg(test)]
mod tests {
    use crate::contracts::ports::PasswordHasher;

    use super::{Argon2Hasher, Argon2HasherSetting};

    fn get_config(time_cost: u32) -> Argon2HasherSetting {
        Argon2HasherSetting {
            pepper: "test-pepper-do-not-use-in-prod".to_string(),
            algorithm: "argon2id".to_string(),
            version: 0x13,
            memory_cost: 19456,
            time_cost: time_cost,
            parallelism: 1,
            output_len: None,
        }
    }

    #[tokio::test]
    async fn test_hash_password() {
        let config = get_config(2);
        let password_hasher = Argon2Hasher::try_new(&config).unwrap();

        let password = "Zasuza13!";

        let hashed_password = password_hasher.hash_password(password).await;

        assert_eq!(true, hashed_password.is_ok())
    }

    #[tokio::test]
    async fn test_verify_password() {
        let config = get_config(2);
        let password_hasher = Argon2Hasher::try_new(&config).unwrap();

        let password = "Zasuza13!";

        let hashed_password = password_hasher.hash_password(password).await.unwrap();

        let config = get_config(3);
        let password_hasher = Argon2Hasher::try_new(&config).unwrap();

        let result = password_hasher
            .verify_password(password, &hashed_password)
            .await
            .unwrap();

        assert_eq!(true, result)
    }
}
