use anyhow::{Context as _, Result, bail};
use std::{fs, path::Path, process::Command};
use tildr_core::{
  config::Config,
  context::Context,
  pick::{self, PickMode},
};

use crate::utils::{
  auto_commit::auto_commit,
  target::{ResolvedTarget, resolve_target},
};

pub struct EditArgs {
  pub target: Option<String>,
  pub profile: Option<String>,
}

pub fn run(ctx: &Context, args: EditArgs) -> Result<()> {
  let target = if let Some(target) = args.target {
    target
  } else {
    pick::target(
      ctx,
      None,
      true,
      Some("Select a file\n-------------\n"),
      PickMode::Managed,
    )?
    .display()
    .to_string()
  };
  if target == "config" {
    return open_editor(&Config::config_path());
  }

  let entry = match resolve_target(ctx, Some(target), args.profile.as_deref())? {
    ResolvedTarget::File(entry) => entry,
    ResolvedTarget::Dir { input, .. } => bail!("Target is a directory: {input}"),
    ResolvedTarget::Interactive => unreachable!(),
  };

  let before = fs::read(&entry.repo_path)?;
  open_editor(&entry.repo_path)?;
  if fs::read(&entry.repo_path)? != before {
    auto_commit(ctx, &format!("edit {}", entry.relative.display()));
  }

  Ok(())
}

fn open_editor(path: &Path) -> Result<()> {
  let editor = preferred_editor(|name| std::env::var(name).ok());
  let status = editor_command(&editor, path)
    .status()
    .with_context(|| format!("Failed to run editor '{editor}'"))?;

  if !status.success() {
    bail!("Editor '{editor}' exited with an error");
  }
  Ok(())
}

pub(crate) fn preferred_editor(variable: impl Fn(&str) -> Option<String>) -> String {
  ["VISUAL", "EDITOR"]
    .into_iter()
    .filter_map(variable)
    .find(|editor| !editor.trim().is_empty())
    .unwrap_or_else(|| "nano".to_string())
}

/// The variable may carry arguments (`code --wait`), so the shell splits it, as
/// Git does.
#[cfg(unix)]
pub(crate) fn editor_command(editor: &str, path: &Path) -> Command {
  if Path::new(editor).is_file() {
    let mut command = Command::new(editor);
    command.arg(path);
    return command;
  }

  let mut command = Command::new("sh");
  command
    .arg("-c")
    .arg(format!("{editor} \"$@\""))
    .arg(editor)
    .arg(path);
  command
}

#[cfg(not(unix))]
pub(crate) fn editor_command(editor: &str, path: &Path) -> Command {
  let mut parts = editor.split_whitespace();
  let mut command = Command::new(parts.next().unwrap_or(editor));
  command.args(parts).arg(path);
  command
}
