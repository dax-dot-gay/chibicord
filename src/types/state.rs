use std::sync::{Arc, OnceLock};

use getset::CloneGetters;
use log::info;

use crate::types::{cli::ChibiCli, config::Config};

static GLOBAL_APP_STATE: OnceLock<State> = OnceLock::new();

#[derive(Clone, CloneGetters)]
#[getset(get_clone = "pub with_prefix")]
pub struct State {
    cli: ChibiCli,
    config: Config,

    #[getset(skip)]
    chibi_client: Arc<reqwest::Client>,

    #[getset(skip)]
    database: Arc<rouchdb::Database>,
}

impl State {
    /// Initialize global state
    pub async fn init(
        cli: ChibiCli,
        config: Config,
    ) -> crate::Result<tokio::task::JoinHandle<crate::Result<()>>> {
        let mut discord_client =
            crate::discord::create_client(config.discord().token().expect("discord.token")).await?;
        let dc_thread: tokio::task::JoinHandle<crate::Result<()>> = if config.discord().shard() {
            tokio::spawn((|| async move {
                discord_client.start_autosharded().await?;
                Ok(())
            })())
        } else {
            tokio::spawn((|| async move {
                discord_client.start().await?;
                Ok(())
            })())
        };

        let chibi_client = Arc::new(
            reqwest::Client::builder()
                .cookie_store(true)
                .build()
                .unwrap(),
        );
        let database = Arc::new(rouchdb::Database::open(
            config.database().expect("database"),
            "chibidb",
        )?);

        let new_state = Self {
            cli,
            config,
            chibi_client,
            database,
        };

        let _ = GLOBAL_APP_STATE.set(new_state);

        info!("Initialized global state.");

        Ok(dc_thread)
    }

    /// Get global state
    pub fn global() -> &'static Self {
        GLOBAL_APP_STATE.get().expect("Global state")
    }

    pub fn cli() -> ChibiCli {
        Self::global().get_cli()
    }

    pub fn config() -> Config {
        Self::global().get_config()
    }

    pub fn chibi_request(
        method: impl Into<reqwest::Method>,
        url: impl Into<String>,
    ) -> reqwest::RequestBuilder {
        let this = Self::global();
        let client = this.chibi_client.clone();
        let request = client
            .request(
                method.into(),
                format!(
                    "{}/api/v1/{}",
                    this.get_config()
                        .chibisafe()
                        .url()
                        .expect("url")
                        .trim_end_matches("/"),
                    url.into().trim_start_matches("/")
                ),
            )
            .header(
                "X-API-Key",
                this.get_config()
                    .chibisafe()
                    .token()
                    .expect("chibisafe.token"),
            );

        request
    }

    pub fn chibi_request_with_key(
        method: impl Into<reqwest::Method>,
        url: impl Into<String>,
        key: Option<impl Into<String>>,
    ) -> reqwest::RequestBuilder {
        let this = Self::global();
        let client = this.chibi_client.clone();
        let request = client
            .request(
                method.into(),
                format!(
                    "{}/api/v1/{}",
                    this.get_config()
                        .chibisafe()
                        .url()
                        .expect("url")
                        .trim_end_matches("/"),
                    url.into().trim_start_matches("/")
                ),
            )
            .header(
                "X-API-Key",
                key.map(|v| v.into()).unwrap_or(
                    this.get_config()
                        .chibisafe()
                        .token()
                        .expect("chibisafe.token"),
                ),
            );

        request
    }

    pub fn database() -> &'static rouchdb::Database {
        &Self::global().database
    }
}
