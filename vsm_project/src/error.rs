use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;
use thiserror::Error;

/// Type alias for Result with VsmError
pub type VsmResult<T> = Result<T, VsmError>;

/// Erreurs du VSM.
#[derive(Error, Debug)]
pub enum VsmError {
    #[error("VSM non initialisé")]
    NotInitialized,

    #[error("VSM déjà initialisé")]
    AlreadyInitialized,

    #[error("Requête invalide: {0}")]
    BadRequest(String),

    #[error("Erreur interne: {0}")]
    InternalError(String),

    #[error("Erreur cryptographique: {0}")]
    CryptoError(String),

    #[error("Erreur de verrouillage mutex: {0}")]
    MutexLockError(String),

    #[error("Permission refusée: {0}")]
    PermissionDenied(String),

    #[error("Données d'initialisation invalides")]
    InvalidInitializationData,
}

/// Ajout de l'implémentation ResponseError pour VsmError
impl ResponseError for VsmError {
    fn error_response(&self) -> HttpResponse {
        // Structure JSON pour l'erreur
        #[derive(Serialize)]
        struct ErrorResponse {
            error: String,
            message: String,
        }

        let (status_code, error_type) = match self {
            VsmError::NotInitialized => (actix_web::http::StatusCode::SERVICE_UNAVAILABLE, "not_initialized"),
            VsmError::AlreadyInitialized => (actix_web::http::StatusCode::CONFLICT, "already_initialized"),
            VsmError::BadRequest(_) => (actix_web::http::StatusCode::BAD_REQUEST, "bad_request"),
            VsmError::InternalError(_) => (actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
            VsmError::CryptoError(_) => (actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, "crypto_error"),
            VsmError::MutexLockError(_) => (actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, "mutex_lock_error"),
            VsmError::PermissionDenied(_) => (actix_web::http::StatusCode::FORBIDDEN, "permission_denied"),
            VsmError::InvalidInitializationData => (actix_web::http::StatusCode::BAD_REQUEST, "invalid_init_data"),
        };

        // Créer la réponse d'erreur JSON
        HttpResponse::build(status_code).json(ErrorResponse {
            error: error_type.to_string(),
            message: self.to_string(),
        })
    }
}