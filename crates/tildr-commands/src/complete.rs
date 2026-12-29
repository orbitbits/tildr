//! Names offered by the shell completion scripts.

use std::collections::BTreeSet;
use tildr_core::context::Context;
use tildr_domain::CompletionKind;

use crate::{group::Groups, profile::Profiles, utils::target::scan_all_entries};

/// Print one candidate per line. Errors are silent: they would end up in the
/// command line that the user is typing.
pub fn run(kind: CompletionKind, word: &str) {
  let Ok(ctx) = Context::load() else {
    return;
  };
  for candidate in candidates(&ctx, kind, word) {
    println!("{candidate}");
  }
}

pub(crate) fn candidates(ctx: &Context, kind: CompletionKind, word: &str) -> BTreeSet<String> {
  let names: Vec<String> = match kind {
    CompletionKind::Files => {
      let prefix = home_prefix(ctx, word);
      scan_all_entries(ctx)
        .unwrap_or_default()
        .iter()
        .map(|entry| format!("{prefix}{}", entry.relative.display()))
        .collect()
    }
    CompletionKind::Profiles => Profiles::load(ctx)
      .map(|profiles| profiles.profiles.into_keys().collect())
      .unwrap_or_default(),
    CompletionKind::Groups => Groups::load(ctx)
      .map(|groups| groups.groups.into_keys().collect())
      .unwrap_or_default(),
  };

  names
    .into_iter()
    .filter(|name| name.starts_with(word) && !name.contains(char::is_control))
    .collect()
}

/// Answer in the style the user started: `~/`, the absolute HOME or relative.
fn home_prefix(ctx: &Context, word: &str) -> String {
  let home = format!("{}/", ctx.home_path.display());
  if word.starts_with("~/") {
    "~/".to_string()
  } else if word.starts_with(&home) {
    home
  } else {
    String::new()
  }
}
