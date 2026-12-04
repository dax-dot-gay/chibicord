use std::collections::HashMap;

use bytesize::ByteSize;
use convert_case::{Case, Casing};
use figment::{
    Figment,
    providers::{Format, Serialized},
};
use getset::CloneGetters;
use log::info;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(try_from = "String", into = "String")]
pub enum EntitySelector {
    User(String),
    UserAt(String),
    Role(String),
    Server(String),
}

impl TryFrom<String> for EntitySelector {
    type Error = crate::Error;
    fn try_from(value: String) -> crate::Result<Self> {
        if value.starts_with("@") {
            Ok(Self::UserAt(value.trim_start_matches("@").to_string()))
        } else if value.contains(":") {
            let splitopt = value.split_once(":");

            let (kind, value) = splitopt
                .map(|(k, v)| (k.to_case(Case::Snake), v.to_string()))
                .expect("delimiter");
            match kind.as_str() {
                "user" | "user_id" => Ok(Self::User(value)),
                "user_at" | "username" => Ok(Self::UserAt(value)),
                "role" | "role_id" => Ok(Self::Role(value)),
                "server" | "server_id" | "guild" | "guild_id" => Ok(Self::Server(value)),
                unknown => Err(crate::Error::config_invalid_entity_selector(format!(
                    "{unknown}:{value}"
                ))),
            }
        } else {
            Err(crate::Error::config_invalid_entity_selector(value))
        }
    }
}

impl Into<String> for EntitySelector {
    fn into(self) -> String {
        match self {
            EntitySelector::User(value) => format!("user:{value}"),
            EntitySelector::UserAt(value) => format!("user_at:{value}"),
            EntitySelector::Role(value) => format!("role:{value}"),
            EntitySelector::Server(value) => format!("server:{value}"),
        }
    }
}

nestify::nest! {
    #[derive(Serialize, Deserialize, CloneGetters, Clone, Debug, Default)]*
    #[getset(get_clone = "pub")]*
    #[serde(default)]*
    pub struct Config {
        /// Path to database
        /// REQUIRED
        database: Option<String>,

        /// Discord connection config
        discord: pub struct ConfigDiscord {
            /// Discord API token
            /// REQUIRED
            #[serde(skip_serializing_if = "Option::is_none")]
            token: Option<String>,

            /// Whether to start in sharded mode
            /// If `true`, uses automatic sharding
            #[serde(skip_serializing_if = "std::ops::Not::not")]
            shard: bool
        },

        /// Chibisafe connection config
        chibisafe: pub struct ConfigChibiSafe {
            /// Chibisafe API token
            /// REQUIRED
            #[serde(skip_serializing_if = "Option::is_none")]
            token: Option<String>,

            /// Base URL (ie `https://chibisafe.example.com`)
            /// REQUIRED
            #[serde(skip_serializing_if = "Option::is_none")]
            url: Option<String>
        },

        /// Entities permitted to do certain actions
        permissions: pub struct ConfigPermissions {
            /// List of entities to allow admin permissions for
            /// For safety, only allows `user:*` and `user_at:*`/`@*`
            #[serde(skip_serializing_if = "Vec::is_empty")]
            admin: Vec<EntitySelector>,

            /// List of entities allowed to upload
            /// If empty, allows all users with access to the bot
            #[serde(skip_serializing_if = "Vec::is_empty")]
            upload: Vec<EntitySelector>,

            /// List of entities allowed to register their own API tokens and upload as themselves.
            /// Only applies to upload operations
            /// Registered users can upload through DMs
            #[serde(skip_serializing_if = "Vec::is_empty")]
            upload_as_self: Vec<EntitySelector>,

            /// Allows uploading even when a quota would prevent it
            /// Files uploaded by a user matching this selector are not counted towards quotas
            #[serde(skip_serializing_if = "Vec::is_empty")]
            bypass_quota: Vec<EntitySelector>
        },

        /// Upload quotas
        /// Quotas are tracked by the bot, so will only be kept up-to-date if files are modified with the bot
        /// If `total` or `default*` are not specified, they are assumed to be unlimited
        /// Admin users are affected by quotas
        quotas: pub struct ConfigQuotas {
            /// Total bot quota
            /// Should probably be left at infinite
            #[serde(skip_serializing_if = "Option::is_none")]
            total: Option<ByteSize>,

            /// Default per-user quota (max storage)
            #[serde(skip_serializing_if = "Option::is_none")]
            default_user: Option<ByteSize>,

            /// Default per-server quota (max storage)
            #[serde(skip_serializing_if = "Option::is_none")]
            default_server: Option<ByteSize>,

            /// Default user per-file quota (max size per file)
            #[serde(skip_serializing_if = "Option::is_none")]
            default_user_file: Option<ByteSize>,

            /// Default server per-file quota (max size per file)
            #[serde(skip_serializing_if = "Option::is_none")]
            default_server_file: Option<ByteSize>,

            /// Entity-specific max quotas
            /// Ignores `role:*`. Server quotas take precedence over user quotas
            /// If `None`, sets to unlimited for this entity
            #[serde(skip_serializing_if = "HashMap::is_empty")]
            entity_max: HashMap<EntitySelector, Option<ByteSize>>,

            /// Entity-specific per-file quotas
            /// Ignores `role:*`. Server quotas take precedence over user quotas
            /// If `None`, sets to unlimited for this entity
            #[serde(skip_serializing_if = "HashMap::is_empty")]
            entity_file: HashMap<EntitySelector, Option<ByteSize>>
        }
    }
}

macro_rules! require_field {
    ($config:ident[$($path:ident).+]) => {
        if $config.$($path()).*.is_none() {
            return Err(crate::Error::config_missing_required_field(stringify!($($path).*)));
        }
    };
}

impl Config {
    /// Load config from files and env
    pub fn load(files: Vec<String>) -> crate::Result<Self> {
        info!("Loading config from: {}", files.join(", "));
        let mut fig = Figment::new().merge(Serialized::defaults(Config::default()));
        for file in files {
            fig = fig.merge(figment::providers::Json::file(file));
        }

        fig = fig.merge(figment::providers::Env::prefixed("CHIBICORD_").split("__"));
        let extracted = fig.extract::<Self>()?;
        require_field!(extracted[discord.token]);
        require_field!(extracted[chibisafe.token]);
        require_field!(extracted[chibisafe.url]);
        require_field!(extracted[database]);

        Ok(extracted)
    }
}
