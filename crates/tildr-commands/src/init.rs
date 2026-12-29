use std::fs;

use anyhow::Result;
use tildr_core::{config::Config, constants::APP_NAME};
use tildr_fs::paths::expand_home;
use tildr_git::{GitIntegration, detect_git_available};
use tildr_ui::{color::Colorize, info, success, warn};
use tildr_utils::traits::Capitalize;

pub struct InitArgs {
  pub repo: Option<String>,
  pub no_git: bool,
  pub force: bool,
  pub quiet: bool,
}

pub fn run(args: InitArgs) -> Result<()> {
  let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Cannot find home directory"))?;

  let repo_path = match args.repo {
    Some(r) => {
      let expanded = expand_home(&r);
      if expanded.is_absolute() {
        expanded
      } else {
        std::env::current_dir()?.join(expanded)
      }
    }
    // Without --repo, keep the configured repository (~/.dotfiles by default).
    None => Config::load()?.repo_path(),
  };

  if repo_path == home {
    anyhow::bail!(
      "Repository cannot be the HOME directory.\n\
     Please specify a subdirectory (e.g. ~/.dotfiles)"
    );
  }

  if !repo_path.starts_with(&home) {
    anyhow::bail!(
      "Repository must be inside your HOME directory.\n\
     HOME: {}\n\
     REPO: {}\n\
     Hint: use something like ~/.dotfiles",
      home.display(),
      repo_path.display()
    );
  }

  let repo_existed = repo_path.exists();
  fs::create_dir_all(&repo_path)?;

  let config_path = Config::config_path();
  let config_existed = config_path.exists();

  if config_existed && !args.force && !args.quiet {
    info(&format!(
      "{} is already initialized. Refreshing git configuration.",
      APP_NAME.to_string().capitalize()
    ));
  }

  if !args.quiet {
    success(&format!(
      "{} repo at {}",
      if repo_existed {
        "Updated".yellow()
      } else {
        "Created".green()
      },
      repo_path.display()
    ));
  }

  let repo_str = if let Some(home) = dirs::home_dir() {
    if let Ok(rel) = repo_path.strip_prefix(&home) {
      format!("~/{}", rel.display())
    } else {
      repo_path.display().to_string()
    }
  } else {
    repo_path.display().to_string()
  };

  let git_available = detect_git_available();
  let mut config = if config_path.exists() {
    Config::load()?
  } else {
    Config::default()
  };
  config.core.repo = repo_str;
  config.git.available = git_available;
  config.save()?;
  if !args.quiet {
    success(&format!(
      "{} config at {}",
      if config_existed {
        "Updated".yellow()
      } else {
        "Created".green()
      },
      config_path.display()
    ));
  }

  if !args.no_git && config.git.operations_enabled() {
    let git = GitIntegration::new(repo_path.clone());
    if !git.is_git_repo() {
      match git.init() {
        Ok(_) => success("Initialized git repository"),
        Err(e) => warn(&format!("Could not initialize git: {}", e)),
      }
    }
  } else if !git_available && !args.quiet {
    info(&format!(
      "Git was not found in PATH. You can run `{}` again after installing git to enable repository integration.",
      APP_NAME
    ));
  }

  let info_format = format!(
    "{} initialized. Run `{} add <file>` to start managing files.",
    APP_NAME.to_string().capitalize(),
    APP_NAME
  );

  if !args.quiet {
    info(&info_format);
  }

  Ok(())
}
