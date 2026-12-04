use clap::Parser;
use fern::colors::{Color, ColoredLevelConfig};

pub(crate) mod types;
mod error;
pub(crate) use error::*;

fn setup_logger(level: impl Into<log::LevelFilter>) -> Result<()> {
    let colors = ColoredLevelConfig::new().trace(Color::White).debug(Color::BrightWhite).info(Color::BrightGreen).warn(Color::BrightYellow).error(Color::BrightRed);
    fern::Dispatch::new().format(move |out, message, record| {
        out.finish(format_args!("[{} {}][{}] {}", chrono::Local::now(), colors.color(record.level()), record.target(), message))
    }).level(level.into()).chain(std::io::stdout()).apply()?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = types::cli::ChibiCli::parse();
    setup_logger(cli.verbosity.filter())?;
    let config_files = cli.get_config_file_paths();
    let config = types::config::Config::load(config_files)?;
    Ok(())
}