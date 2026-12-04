use poise::serenity_prelude;

/// Internal error
#[derive(Debug, thiserror::Error, thiserror_ext::Arc, thiserror_ext::Construct)]
#[thiserror_ext(newtype(name = Error))]
pub enum ErrorKind {
    #[error("Unknown error: {0:?}")]
    #[construct(skip)]
    Unknown(#[from] anyhow::Error),

    #[error("Invalid EntitySelector in config: {0}")]
    ConfigInvalidEntitySelector(String),

    #[error("Logging configuration error: {0:?}")]
    #[construct(skip)]
    LoggingConfig(#[from] log::SetLoggerError),

    #[error("Missing required field in config: {0}")]
    ConfigMissingRequiredField(String),

    #[error("Configuration error: {0}")]
    #[construct(skip)]
    ConfigError(#[from] figment::Error),

    #[error("Discord internal error: {0}")]
    #[construct(skip)]
    Serenity(#[from] serenity_prelude::Error),

    #[error("Database error: {0}")]
    #[construct(skip)]
    Database(#[from] rouchdb::RouchError),

    #[error("Join error: {0}")]
    #[construct(skip)]
    JoinError(#[from] tokio::task::JoinError)
}

pub type Result<T> = std::result::Result<T, Error>;

/// Error that can be reported to discord
#[derive(Debug, thiserror::Error, thiserror_ext::Arc, thiserror_ext::Construct)]
#[thiserror_ext(newtype(name = AppError))]
pub enum AppErrorKind {
    #[error("Unhandled internal error: ```\n{0:#?}\n```")]
    #[construct(skip)]
    Internal(Error)
}

impl<T: Into<Error>> From<T> for AppErrorKind {
    fn from(value: T) -> Self {
        AppErrorKind::Internal(value.into())
    }
}

pub type AppResult<T> = std::result::Result<T, AppError>;