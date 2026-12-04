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
}

pub type Result<T> = std::result::Result<T, Error>;
