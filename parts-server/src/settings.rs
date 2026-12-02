//! Settings of the parts server: the command line options (and their environment
//! variables) win over the configuration file (`--config`, TOML with the option names as
//! keys, see `parts-server.example.toml`), the file over the defaults.

use crate::storage::StorageKind;
use clap::Parser;
use openecraft_auth::server_config;
use openecraft_parts::api::DEFAULT_PORT;
use openecraft_parts::legal::LegalNotice;
use serde::Deserialize;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Data portal (global parts database) server for OpenECraft")]
pub struct Args {
    /// Configuration file (TOML) with the settings of the options below, e.g.
    /// `bind = "0.0.0.0:8090"`; options given on the command line win.
    #[arg(long, env = "OPENECRAFT_PARTS_SERVER_CONFIG")]
    config: Option<PathBuf>,
    /// Address to listen on [default: 127.0.0.1:8090].
    #[arg(long)]
    bind: Option<SocketAddr>,
    /// Storage backend. Default: JSON for a `.json` data file, SQLite otherwise.
    #[arg(long, value_enum)]
    storage: Option<StorageKind>,
    /// Database file (created with the example and the bundled catalogs if missing)
    /// [default: parts-db.sqlite].
    #[arg(long)]
    data: Option<PathBuf>,
    /// Copy all data of this database into a new, empty `--data` database first
    /// (e.g. `--migrate-from parts-db.json` when changing to SQLite).
    #[arg(long)]
    migrate_from: Option<PathBuf>,
    /// Administrator token. Without a token changes need user accounts.
    #[arg(long, env = "OPENECRAFT_TOKEN", hide_env_values = true)]
    token: Option<String>,
    /// Create this administrator account (or reset its password) at startup; the
    /// password is read from OPENECRAFT_ADMIN_PASSWORD.
    #[arg(long, env = "OPENECRAFT_ADMIN_USER")]
    admin_user: Option<String>,
    /// Install or update bundled manufacturer catalogs at startup: `all` or ids
    /// (e.g. `siemens`). Parts changed by users are kept.
    #[arg(long, value_delimiter = ',')]
    install_catalogs: Vec<String>,
    /// Access settings: directories (Active Directory, LDAP), roles and grants.
    /// Default: `<data>.access.json` next to the database.
    #[arg(long)]
    access: Option<PathBuf>,
    /// Let users register themselves (`true`) or not (`false`) as readers; without it
    /// administrators switch it on the web page.
    #[arg(long, env = "OPENECRAFT_REGISTRATION", value_parser = clap::builder::BoolishValueParser::new())]
    registration: Option<bool>,
    /// Show the dashboard (graphs of the parts) on the web page (`true`) or not
    /// (`false`); without it administrators switch it on the web page.
    #[arg(long, env = "OPENECRAFT_DASHBOARD", value_parser = clap::builder::BoolishValueParser::new())]
    dashboard: Option<bool>,
    /// Reverse proxy whose `CF-Connecting-IP` or `X-Forwarded-For` header names the
    /// client (counted for failed sign-ins), e.g. `127.0.0.1` for cloudflared on this
    /// machine; repeatable.
    #[arg(long = "trusted-proxy", value_delimiter = ',')]
    trusted_proxies: Vec<IpAddr>,
    /// Path the server is also reached under behind a reverse proxy that sends it on,
    /// e.g. `/parts` for `https://example.com/parts`; the root keeps working.
    #[arg(long, env = "OPENECRAFT_BASE_PATH")]
    base_path: Option<String>,
}

/// The configuration file: the options without `--config` and `--migrate-from`.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct File {
    bind: Option<SocketAddr>,
    storage: Option<StorageKind>,
    data: Option<PathBuf>,
    token: Option<String>,
    admin_user: Option<String>,
    install_catalogs: Vec<String>,
    access: Option<PathBuf>,
    registration: Option<bool>,
    dashboard: Option<bool>,
    trusted_proxies: Vec<IpAddr>,
    base_path: Option<String>,
    /// The legal notice of the operator (`[legal]`; the variables `OPENECRAFT_LEGAL_…` win).
    legal: LegalNotice,
}

/// The settings the server runs with.
#[derive(Debug, PartialEq)]
pub struct Settings {
    pub bind: SocketAddr,
    pub storage: StorageKind,
    pub data: PathBuf,
    pub migrate_from: Option<PathBuf>,
    /// Administrator token (not empty).
    pub token: Option<String>,
    /// Administrator to create (not empty).
    pub admin_user: Option<String>,
    pub install_catalogs: Vec<String>,
    pub access: PathBuf,
    /// Registration of users fixed by the start options; `None`: as administrators set it.
    pub registration: Option<bool>,
    /// Dashboard shown or hidden by the start options; `None`: as administrators set it.
    pub dashboard: Option<bool>,
    /// Reverse proxies whose headers name the client.
    pub trusted_proxies: Vec<IpAddr>,
    /// Path the server is also reached under (`/parts`, no trailing slash).
    pub base_path: Option<String>,
    /// The legal notice of the operator, shown by the web page.
    pub legal: LegalNotice,
}

impl Settings {
    /// The settings of the command line and of its configuration file.
    pub fn new(args: Args) -> Result<Settings, String> {
        let file = match &args.config {
            Some(path) => server_config::load(path)?,
            None => File::default(),
        };
        let mut settings = Settings::checked(args, file)?;
        settings.legal = settings.legal.with_environment(|variable| std::env::var(variable).ok());
        Ok(settings)
    }

    /// [`Settings::merge`] with the settings that can be wrong checked.
    fn checked(args: Args, file: File) -> Result<Settings, String> {
        let base_path = openecraft_web::base_path::parse(args.base_path.as_deref().or(file.base_path.as_deref()).unwrap_or(""))?;
        Ok(Settings { base_path, ..Settings::merge(args, file) })
    }

    fn merge(args: Args, file: File) -> Settings {
        let in_file = |p: PathBuf| match &args.config {
            Some(config) => server_config::relative_to(config, p),
            None => p,
        };
        let data = args.data.or(file.data.map(in_file)).unwrap_or_else(|| PathBuf::from("parts-db.sqlite"));
        let access = args.access.or(file.access.map(in_file)).unwrap_or_else(|| data.with_extension("access.json"));
        Settings {
            bind: args.bind.or(file.bind).unwrap_or(SocketAddr::from(([127, 0, 0, 1], DEFAULT_PORT))),
            storage: StorageKind::resolve(args.storage.or(file.storage), &data),
            migrate_from: args.migrate_from,
            token: args.token.or(file.token).filter(|t| !t.trim().is_empty()),
            admin_user: args.admin_user.or(file.admin_user).filter(|n| !n.trim().is_empty()),
            install_catalogs: if args.install_catalogs.is_empty() { file.install_catalogs } else { args.install_catalogs },
            registration: args.registration.or(file.registration),
            dashboard: args.dashboard.or(file.dashboard),
            trusted_proxies: if args.trusted_proxies.is_empty() { file.trusted_proxies } else { args.trusted_proxies },
            base_path: None,
            legal: file.legal,
            data,
            access,
        }
    }
}

#[cfg(test)]
mod tests;
