use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("not found")]
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Erro interno do servidor.",
            ),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Recurso não encontrado."),
        };

        let body = format!(
            "<h1>{}</h1><p>{}</p><a href=\"/\">Voltar ao início</a>",
            status.as_u16(),
            message,
        );

        (status, Html(body)).into_response()
    }
}
