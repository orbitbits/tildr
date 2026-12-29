use anyhow::{Result, bail};
use tildr_core::{constants::APP_NAME, context::Context};
use tildr_domain::GitMode;
use tildr_git::GitIntegration;

pub struct GitArgs {
  pub mode: GitMode,
}

pub fn run(ctx: &Context, args: GitArgs) -> Result<()> {
  match args.mode {
    GitMode::Status => run_status(ctx),
    GitMode::Run(args) => run_any(ctx, &args),
  }
}

fn run_any(ctx: &Context, args: &[String]) -> Result<()> {
  let git = GitIntegration::new(ctx.repo_path.clone());
  // Without this check git would use a repository of a parent directory.
  if !git.is_git_repo() {
    bail!("{} is not a Git repository", ctx.repo_path.display());
  }
  let status = git.passthrough(args)?;
  if !status.success() {
    // Scripts rely on the exit code of git, and git already explained itself.
    std::process::exit(status.code().unwrap_or(1));
  }
  Ok(())
}

fn run_status(ctx: &Context) -> Result<()> {
  let git_dir = format!("--git-dir={}", ctx.repo_path.join(".git").display());
  let work_tree = format!("--work-tree={}", ctx.repo_path.display());

  // --porcelain: stable and parseable output; empty = clean
  let porcelain = tildr_git::git_command()
    .args([&git_dir, &work_tree, "status", "--porcelain"])
    .output()?;

  if !porcelain.status.success() {
    bail!(
      "git status failed: {}",
      String::from_utf8_lossy(&porcelain.stderr).trim()
    );
  }

  let is_clean = porcelain.stdout.is_empty();

  if is_clean {
    let msg = "Nothing to commit, working tree clean.";
    tildr_ui::success(msg);
    return Ok(());
  }

  // There are changes — it displays a warning and then the normal output of git status.
  let msg = format!("Some files below are not tracked by {}\n", APP_NAME);
  tildr_ui::info(&msg);

  tildr_git::git_command()
    .args([&git_dir, &work_tree, "status"])
    .status()?;

  Ok(())
}
