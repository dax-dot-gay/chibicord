use clap::Parser;
use fern::colors::{Color, ColoredLevelConfig};

mod error;
pub(crate) mod types;
pub(crate) use error::*;

use crate::types::state::State;
pub(crate) mod discord;

fn setup_logger(level: impl Into<log::LevelFilter>) -> Result<()> {
    let colors = ColoredLevelConfig::new()
        .trace(Color::White)
        .debug(Color::BrightWhite)
        .info(Color::BrightGreen)
        .warn(Color::BrightYellow)
        .error(Color::BrightRed);
    fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "[{} {}][{}] {}",
                chrono::Local::now(),
                colors.color(record.level()),
                record.target(),
                message
            ))
        })
        .level(level.into())
        .level_for("tracing", log::LevelFilter::Warn)
        .level_for("h2", log::LevelFilter::Info)
        .level_for("serenity", log::LevelFilter::Warn)
        .chain(std::io::stdout())
        .apply()?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = types::cli::ChibiCli::parse();
    setup_logger(cli.verbosity.filter())?;
    let config_files = cli.get_config_file_paths();
    let config = types::config::Config::load(config_files)?;
    let bot = State::init(cli, config).await?;
    bot.await??;
    Ok(())
}
