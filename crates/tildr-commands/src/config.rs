use anyhow::Result;
use tildr_core::{config::Config, settings::KEYS};
use tildr_domain::ConfigMode;
use tildr_ui::{success, warn};

/// Runs without a context, so it also works before `tildr init`.
pub fn run(mode: &ConfigMode) -> Result<()> {
  match mode {
    ConfigMode::Path => println!("{}", Config::config_path().display()),
    ConfigMode::Get { key: Some(key) } => println!("{}", Config::load()?.get(key)?),
    ConfigMode::Get { key: None } => {
      let config = Config::load()?;
      for key in KEYS {
        println!("{key} = {}", config.get(key)?);
      }
    }
    ConfigMode::Set { key, value } => {
      let mut config = Config::load()?;
      config.set(key, value)?;
      config.save()?;
      success(&format!("{key} = {}", config.get(key)?));

      if key == "core.repo" && !config.repo_path().exists() {
        warn(&format!(
          "{} does not exist yet. Run `tildr init` or `tildr import` to create it.",
          config.repo_path().display()
        ));
      }
    }
  }
  Ok(())
}
