use anyhow::{Result, bail};
use std::path::Path;
use tildr_core::context::Context;
use tildr_git::GitIntegration;
use tildr_ui::info;
use tildr_utils::pager::page_string;

use crate::utils::target::{logical_home_candidates, storage_to_home_relative};

pub struct LogArgs {
  pub target: Option<String>,
  pub limit: Option<usize>,
  pub patch: bool,
  pub less: bool,
}

pub fn run(ctx: &Context, args: LogArgs) -> Result<()> {
  let git = GitIntegration::new(ctx.repo_path.clone());
  if !git.is_git_repo() {
    bail!("The Tildr repository is not under Git, so there is no history.");
  }

  let color = if console::colors_enabled() {
    "--color=always"
  } else {
    "--color=never"
  };
  let mut command: Vec<String> = [
    "log",
    color,
    "--date=format:%Y-%m-%d %H:%M",
    "--pretty=format:%C(yellow)%h%C(reset)  %ad  %s",
  ]
  .map(str::to_string)
  .to_vec();
  if let Some(limit) = args.limit {
    command.push(format!("--max-count={limit}"));
  }
  if args.patch {
    command.push("--patch".to_string());
  }
  if let Some(target) = &args.target {
    command.push("--".to_string());
    command.extend(storage_pathspecs(ctx, target)?);
  }

  let output = git.stdout(&command)?;
  if output.is_empty() {
    match &args.target {
      Some(target) => bail!("No history found for {target}"),
      None => info("No commits yet"),
    }
  } else if args.less {
    page_string(&output)?;
  } else {
    println!("{}", output.trim_end());
  }
  Ok(())
}

/// Every place where the file may have been stored. The file does not have to
/// exist now, so deleted files have a history too.
fn storage_pathspecs(ctx: &Context, target: &str) -> Result<Vec<String>> {
  let mut specs = Vec::new();
  for candidate in logical_home_candidates(ctx, target)? {
    let logical = storage_to_home_relative(&ctx.repo_path, &candidate);
    if logical.as_os_str().is_empty() {
      bail!("Give a file or directory inside HOME.");
    }
    specs.extend(pathspecs(&logical));
  }
  Ok(specs)
}

pub(crate) fn pathspecs(logical: &Path) -> Vec<String> {
  let path = logical.display().to_string();
  let mut escaped = String::with_capacity(path.len());
  for c in path.chars() {
    if matches!(c, '*' | '?' | '[' | ']' | '\\') {
      escaped.push('\\');
    }
    escaped.push(c);
  }

  vec![
    format!(":(top,literal)common/{path}"),
    format!(":(top,literal){path}"),
    format!(":(top,glob)profiles/*/{escaped}"),
    format!(":(top,glob)profiles/*/{escaped}/**"),
  ]
}
