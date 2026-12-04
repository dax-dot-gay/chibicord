use clap_verbosity_flag::InfoLevel;

/// CLI for launching Chibicord
#[derive(Clone, Debug, clap::Parser)]
#[command(version, about, long_about = None)]
pub struct ChibiCli {
    #[command(flatten)]
    pub verbosity: clap_verbosity_flag::Verbosity<InfoLevel>,

    /// Config file location(s)
    /// Applied in order provided
    #[arg(short, long)]
    pub config: Vec<String>,
}

impl ChibiCli {
    /// Resolve config file paths or default
    pub fn get_config_file_paths(&self) -> Vec<String> {
        if self.config.len() > 0 {
            self.config.clone()
        } else {
            vec![String::from("config.json")]
        }
    }
}
