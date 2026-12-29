//! Commands that the user wants after links or synchronized files change.
//!
//! The commands come from the repository, which may have been cloned from
//! someone else. They only run after an approval stored outside the repository,
//! next to `config.toml`, so a commit cannot approve its own commands.

use anyhow::{Context as _, Result, bail};
use console::style;
use serde::{Deserialize, Serialize};
use std::{
  collections::BTreeMap,
  fs, io,
  path::{Path, PathBuf},
  process::Command,
};
use tildr_core::{config::Config, context::Context};
use tildr_domain::{HookEvent, HookMode};
use tildr_fs::utils::write_atomic;
use tildr_ui::{info, success, warn};
use tildr_utils::{confirm::confirm, fs::tildr_dir};

use crate::utils::auto_commit::auto_commit;

/// Set while a hook runs, so that a hook that calls Tildr does not start others.
const RUNNING: &str = "TILDR_HOOK";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Hook {
  pub event: String,
  pub command: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct HooksFile {
  #[serde(default)]
  hooks: Vec<Hook>,
}

/// Approved hooks of each repository path, with the exact command.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Approvals(BTreeMap<PathBuf, Vec<Hook>>);

impl Approvals {
  fn path() -> PathBuf {
    Config::config_path().with_file_name("approved-hooks.json")
  }

  fn load() -> Result<Self> {
    read_json(&Self::path())
  }

  fn save(&self) -> Result<()> {
    let path = Self::path();
    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent)?;
    }
    write_atomic(&path, serde_json::to_string_pretty(self)?)
  }

  fn contains(&self, ctx: &Context, hook: &Hook) -> bool {
    self
      .0
      .get(&ctx.repo_path)
      .is_some_and(|hooks| hooks.contains(hook))
  }
}

pub fn run(ctx: &Context, mode: &HookMode) -> Result<()> {
  match mode {
    HookMode::Add { event, command } => add(ctx, *event, command),
    HookMode::Remove { number } => remove(ctx, *number),
    HookMode::List => list(ctx),
    HookMode::Approve { force } => approve(ctx, *force),
  }
}

/// Run the approved hooks of an event. A failing hook does not undo or fail the
/// operation that already happened.
pub fn trigger(ctx: &Context, event: HookEvent, quiet: bool) {
  if std::env::var_os(RUNNING).is_some() {
    return;
  }
  if let Err(err) = run_event(ctx, event, quiet) {
    warn(&format!("Hooks were not run: {err:#}"));
  }
}

fn run_event(ctx: &Context, event: HookEvent, quiet: bool) -> Result<()> {
  let mut hooks = load(ctx)?;
  hooks.retain(|hook| hook.event == event_name(event));
  if hooks.is_empty() {
    return Ok(());
  }

  let approvals = Approvals::load()?;
  let (approved, pending): (Vec<Hook>, Vec<Hook>) = hooks
    .into_iter()
    .partition(|hook| approvals.contains(ctx, hook));

  for hook in &approved {
    if !quiet {
      info(&format!("Hook: {}", printable(&hook.command)));
    }
    let status = Command::new("sh")
      .args(["-c", &hook.command])
      .current_dir(&ctx.home_path)
      .env(RUNNING, event_name(event))
      .env("TILDR_REPO", &ctx.repo_path)
      .status();
    match status {
      Ok(status) if status.success() => {}
      Ok(status) => warn(&format!(
        "Hook failed ({status}): {}",
        printable(&hook.command)
      )),
      Err(err) => warn(&format!(
        "Hook could not run ({err}): {}",
        printable(&hook.command)
      )),
    }
  }

  if !pending.is_empty() {
    warn(&format!(
      "{} hook(s) of the repository were not run. Review them with `tildr hook approve`.",
      pending.len()
    ));
  }
  Ok(())
}

fn add(ctx: &Context, event: HookEvent, command: &str) -> Result<()> {
  let command = command.trim();
  if command.is_empty() {
    bail!("The command cannot be empty.");
  }
  let hook = Hook {
    event: event_name(event).to_string(),
    command: command.to_string(),
  };

  let mut hooks = load(ctx)?;
  if hooks.contains(&hook) {
    bail!("This hook already exists. See `tildr hook list`.");
  }
  hooks.push(hook.clone());
  save(ctx, hooks)?;
  approve_all(ctx, &[hook])?;

  success(&format!(
    "Hook added: after {}, {}",
    event_name(event),
    printable(command)
  ));
  auto_commit(ctx, &format!("hook add {}", event_name(event)));
  Ok(())
}

fn remove(ctx: &Context, number: usize) -> Result<()> {
  let mut hooks = load(ctx)?;
  if number == 0 || number > hooks.len() {
    bail!("There is no hook {number}. See `tildr hook list`.");
  }
  let hook = hooks.remove(number - 1);
  save(ctx, hooks)?;

  let mut approvals = Approvals::load()?;
  if let Some(approved) = approvals.0.get_mut(&ctx.repo_path) {
    approved.retain(|other| *other != hook);
    approvals.save()?;
  }

  success(&format!("Hook removed: {}", printable(&hook.command)));
  auto_commit(ctx, &format!("hook remove {}", hook.event));
  Ok(())
}

fn list(ctx: &Context) -> Result<()> {
  let hooks = load(ctx)?;
  if hooks.is_empty() {
    info("No hooks. Add one with: tildr hook add apply '<command>'");
    return Ok(());
  }

  let approvals = Approvals::load()?;
  for (index, hook) in hooks.iter().enumerate() {
    let state = if approvals.contains(ctx, hook) {
      style("approved").green()
    } else {
      style("not approved").yellow()
    };
    println!(
      "{}  after {}  {state}  {}",
      index + 1,
      printable(&hook.event),
      printable(&hook.command)
    );
  }
  Ok(())
}

fn approve(ctx: &Context, force: bool) -> Result<()> {
  let approvals = Approvals::load()?;
  let mut pending = load(ctx)?;
  pending.retain(|hook| !approvals.contains(ctx, hook));
  if pending.is_empty() {
    success("Every hook is already approved on this machine");
    return Ok(());
  }

  println!("These commands will run on this machine, as your user:");
  for hook in &pending {
    println!(
      "  after {}: {}",
      printable(&hook.event),
      printable(&hook.command)
    );
  }
  confirm(force, "Approve them? [y/N]: ")?;
  approve_all(ctx, &pending)?;
  success(&format!("{} hook(s) approved", pending.len()));
  Ok(())
}

fn approve_all(ctx: &Context, hooks: &[Hook]) -> Result<()> {
  let mut approvals = Approvals::load()?;
  approvals
    .0
    .entry(ctx.repo_path.clone())
    .or_default()
    .extend_from_slice(hooks);
  approvals.save()
}

fn event_name(event: HookEvent) -> &'static str {
  match event {
    HookEvent::Apply => "apply",
    HookEvent::Sync => "sync",
  }
}

/// Show control characters, which could hide part of a command in the terminal.
pub(crate) fn printable(text: &str) -> String {
  text
    .chars()
    .flat_map(|c| {
      let escape = c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
      let escaped: Vec<char> = if escape {
        c.escape_unicode().collect()
      } else {
        vec![c]
      };
      escaped
    })
    .collect()
}

fn hooks_path(ctx: &Context) -> PathBuf {
  tildr_dir(&ctx.repo_path).join("hooks.json")
}

fn load(ctx: &Context) -> Result<Vec<Hook>> {
  Ok(read_json::<HooksFile>(&hooks_path(ctx))?.hooks)
}

fn save(ctx: &Context, hooks: Vec<Hook>) -> Result<()> {
  let data = serde_json::to_string_pretty(&HooksFile { hooks })?;
  write_atomic(&hooks_path(ctx), data)
}

fn read_json<T: Default + serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
  let data = match fs::read_to_string(path) {
    Ok(data) => data,
    Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
    Err(err) => return Err(err).with_context(|| format!("failed to read {}", path.display())),
  };
  serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))
}
