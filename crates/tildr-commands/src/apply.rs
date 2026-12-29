use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;

use anyhow::{Result, bail};
use serde::Serialize;
use tildr_core::context::Context;
use tildr_domain::HookEvent;
use tildr_fs::{
  symlink::{create_symlink, is_symlink, is_symlink_to, is_symlink_within, reaches_through_parent},
  utils::remove_file_or_dir,
};
use tildr_ui::{
  output::{ActionLog, SummaryKind, print_actions, print_summary},
  warn,
};
use tildr_utils::ops::discard;

use crate::{
  hook,
  profile::Profiles,
  utils::{
    local_state::LocalState,
    target::{ManagedEntryProfile, effective_entries, scan_all_entries_with_profile},
  },
};

#[derive(Default)]
pub struct ApplyArgs {
  pub check: bool,
  pub dry_run: bool,
  pub force: bool,
  pub verbose: bool,
  pub quiet: bool,
  /// With `check`, print the problems as JSON.
  pub json: bool,
  pub no_hooks: bool,
}

#[derive(Serialize)]
struct CheckResult {
  checked: usize,
  issues: Vec<CheckIssue>,
}

#[derive(Serialize)]
struct CheckIssue {
  filepath: String,
  problem: String,
}

pub fn run(ctx: &Context, args: ApplyArgs) -> Result<()> {
  if !ctx.repo_path.exists() {
    warn("Repository not initialized. Run `tildr init` first.");
    return Ok(());
  }

  let entries = scan_all_entries_with_profile(ctx)?;
  let profiles = Profiles::load(ctx)?;
  let mut by_filepath: HashMap<PathBuf, Vec<ManagedEntryProfile>> = HashMap::new();
  for entry in entries {
    by_filepath
      .entry(entry.filepath.clone())
      .or_default()
      .push(entry);
  }
  let effective_by_filepath: HashMap<PathBuf, ManagedEntryProfile> =
    effective_entries(&ctx.repo_path, &profiles, &by_filepath)
      .into_iter()
      .map(|entry| (entry.filepath.clone(), entry))
      .collect();
  let mut state = LocalState::load(ctx)?;
  // Links whose source left the repository are handled like inactive ones.
  let files: BTreeSet<PathBuf> = by_filepath
    .keys()
    .cloned()
    .chain(state.orphans(ctx))
    .collect();
  let mut linked = BTreeSet::new();

  let mut actions = Vec::new();
  let mut created = 0;
  let mut updated = 0;
  let mut removed = 0;
  let mut up_to_date = 0;
  let mut check_issues = 0;

  for file in &files {
    let file_str = file.display().to_string();
    let home = ctx.home_path.join(file);
    let Some(entry) = effective_by_filepath.get(file) else {
      if is_symlink(&home) && is_symlink_within(&home, &ctx.repo_path) {
        if args.check {
          check_issues += 1;
          actions.push(ActionLog {
            action: "Unexpected".to_string(),
            file: file_str,
          });
        } else {
          actions.push(ActionLog {
            action: if args.dry_run {
              "Would unlink".to_string()
            } else {
              "Unlinked".to_string()
            },
            file: file_str,
          });
          removed += 1;
          if !args.dry_run {
            remove_file_or_dir(&home)?;
          }
        }
      }
      continue;
    };
    let repo = &entry.repo_path;

    if !repo.exists() {
      continue;
    }

    let exists = home.exists();
    let is_link = is_symlink(&home);

    // --- Case 1: Correct symlink ---
    if (is_link && is_symlink_to(&home, repo)) || reaches_through_parent(&home, repo) {
      up_to_date += 1;
      linked.insert(file.clone());

      if args.verbose && !args.quiet {
        actions.push(ActionLog {
          action: "Unchanged".to_string(),
          file: file_str,
        });
      }

      continue;
    }

    if args.check {
      check_issues += 1;

      let action = if is_link {
        "Broken"
      } else if !exists {
        "Missing"
      } else {
        "Conflict"
      };

      actions.push(ActionLog {
        action: action.to_string(),
        file: file_str,
      });

      continue;
    }

    // --- Decide action type ---
    let (action_str, is_update, needs_removal) = if is_link {
      ("Updated", true, true)
    } else if !exists {
      ("Created", false, false)
    } else if args.force {
      ("Updated", true, true)
    } else {
      up_to_date += 1;

      if args.verbose && !args.quiet {
        actions.push(ActionLog {
          action: "Skipped".to_string(),
          file: file_str,
        });
      }

      continue;
    };

    // --- Dry run ---
    if args.dry_run {
      let action = if is_update {
        "Would update"
      } else {
        "Would create"
      };

      actions.push(ActionLog {
        action: action.to_string(),
        file: file_str,
      });

      if is_update {
        updated += 1;
      } else {
        created += 1;
      }

      continue;
    }

    // --- Apply changes ---
    if needs_removal {
      discard(&home)?;
    }

    if let Some(parent) = home.parent() {
      fs::create_dir_all(parent)?;
    }

    create_symlink(repo, &home)?;
    linked.insert(file.clone());

    actions.push(ActionLog {
      action: action_str.to_string(),
      file: file_str,
    });

    if is_update {
      updated += 1;
    } else {
      created += 1;
    }
  }

  if !args.check && !args.dry_run && state.links != linked {
    state.links = linked;
    if let Err(err) = state.save(ctx) {
      warn(&format!("Could not record the created links: {err:#}"));
    }
  }

  if args.json {
    let result = CheckResult {
      checked: up_to_date + check_issues,
      issues: actions
        .iter()
        .map(|issue| CheckIssue {
          filepath: format!("~/{}", issue.file),
          problem: issue.action.to_lowercase(),
        })
        .collect(),
    };
    println!("{}", serde_json::to_string_pretty(&result)?);
  }
  let quiet = args.quiet || args.json;

  print_actions(&actions, quiet);

  print_summary(
    if args.check {
      SummaryKind::Check {
        checked: up_to_date + check_issues,
        issues: check_issues,
      }
    } else {
      SummaryKind::Apply {
        created,
        updated,
        removed,
        up_to_date,
      }
    },
    args.dry_run,
    quiet,
  );

  if args.check && check_issues > 0 {
    bail!(
      "apply check failed: {} managed file{} not correctly linked",
      check_issues,
      if check_issues == 1 { " is" } else { "s are" }
    );
  }

  let changed = created + updated + removed > 0;
  if changed && !args.check && !args.dry_run && !args.no_hooks {
    hook::trigger(ctx, HookEvent::Apply, args.quiet);
  }

  Ok(())
}
