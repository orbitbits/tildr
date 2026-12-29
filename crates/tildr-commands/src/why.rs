use anyhow::Result;
use serde::Serialize;
use tildr_core::context::Context;
use tildr_crypto::EncryptManifest;
use tildr_repo::ignore::IgnoreMatcher;
use tildr_ui::color::Colorize;
use tildr_utils::ops::{HomeState, ManagedPathOp};

use crate::{
  profile::{Profiles, display_profile_name},
  utils::target::{logical_path, scan_all_entries},
};

#[derive(Debug, Serialize)]
pub(crate) struct Explanation {
  pub filepath: String,
  pub active_profile: Option<String>,
  pub profile_reason: String,
  /// Places that Tildr checks, in order. The first existing one is used.
  pub candidates: Vec<Candidate>,
  /// Profiles with a variant that this machine does not consider.
  pub other_profiles: Vec<String>,
  pub ignored_by: Option<String>,
  pub secret: bool,
  pub home: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct Candidate {
  pub profile: String,
  pub source: String,
  pub state: &'static str,
}

pub fn run(ctx: &Context, target: &str, json: bool) -> Result<()> {
  let explanation = explain(ctx, target)?;
  if json {
    println!("{}", serde_json::to_string_pretty(&explanation)?);
  } else {
    print(&explanation);
  }
  Ok(())
}

pub(crate) fn explain(ctx: &Context, target: &str) -> Result<Explanation> {
  let relative = logical_path(ctx, target)?;
  let profiles = Profiles::load(ctx)?;
  let checked = profiles.candidates(&ctx.repo_path, &relative.to_string_lossy());
  let active = checked.iter().position(|(_, path)| path.is_file());

  let candidates = checked
    .iter()
    .enumerate()
    .map(|(index, (profile, path))| Candidate {
      profile: display_profile_name(profile).to_string(),
      source: path
        .strip_prefix(&ctx.repo_path)
        .unwrap_or(path)
        .display()
        .to_string(),
      state: match active {
        Some(active) if active == index => "active",
        _ if path.is_file() => "shadowed",
        _ => "absent",
      },
    })
    .collect();

  let mut other_profiles: Vec<String> = scan_all_entries(ctx)?
    .into_iter()
    .filter(|entry| {
      entry.relative == relative && !checked.iter().any(|(_, path)| *path == entry.repo_path)
    })
    .map(|entry| entry.profile)
    .collect();
  other_profiles.sort();

  let home_path = ctx.home_path.join(&relative);
  let home = match active.map(|index| &checked[index].1) {
    Some(source) => match ManagedPathOp::new(&home_path, source, &ctx.repo_path).home_state() {
      HomeState::Absent => "missing link",
      HomeState::Linked | HomeState::InsideLinkedDirectory => "linked",
      HomeState::LinkedToOther => "linked to another file of the repository",
      HomeState::Unmanaged => "not a symlink",
    },
    None if home_path.symlink_metadata().is_ok() => "not managed by Tildr",
    None => "not in HOME",
  };

  Ok(Explanation {
    filepath: format!("~/{}", relative.display()),
    profile_reason: profiles.reason(),
    active_profile: profiles.active,
    candidates,
    other_profiles,
    ignored_by: IgnoreMatcher::from_repo(&ctx.repo_path)?.matching_pattern(&relative),
    secret: EncryptManifest::new(&ctx.repo_path)
      .entries()?
      .iter()
      .any(|secret| relative.starts_with(secret)),
    home,
  })
}

fn print(explanation: &Explanation) {
  let profile = explanation.active_profile.as_deref().unwrap_or("none");
  println!("{}", explanation.filepath.bold());
  println!(
    "  Active profile: {profile} ({})",
    explanation.profile_reason
  );
  println!("  HOME: {}", explanation.home);

  println!("  Checked in this order:");
  for candidate in &explanation.candidates {
    let line = format!(
      "    {:<9} {} ({})",
      candidate.state, candidate.source, candidate.profile
    );
    println!(
      "{}",
      if candidate.state == "active" {
        line.green()
      } else {
        line
      }
    );
  }

  if !explanation.other_profiles.is_empty() {
    println!(
      "  Also in inactive profiles: {}",
      explanation.other_profiles.join(", ")
    );
  }
  if let Some(pattern) = &explanation.ignored_by {
    println!("  Not linked: .tildrignore has the pattern '{pattern}'");
  }
  if explanation.secret {
    println!("  Registered as a secret: only the encrypted bundle goes to Git");
  }
  if !explanation
    .candidates
    .iter()
    .any(|candidate| candidate.state == "active")
  {
    println!("  No file is active, so Tildr does not link this path");
  }
}
