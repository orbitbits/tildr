//! Rules that choose the profile of a machine.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt, fs, process::Command, sync::OnceLock};

use crate::profile::ProfileDef;

/// Conditions that must all hold for a machine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchRule {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub host: Option<String>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub os: Option<String>,
  /// `NAME` or `NAME=VALUE`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub env: Option<String>,
}

impl MatchRule {
  pub fn new(host: Option<String>, os: Option<String>, env: Option<String>) -> Result<Self> {
    let rule = Self { host, os, env };
    if rule.conditions() == 0 {
      bail!("Give at least one of --host, --os or --env.");
    }
    if [&rule.host, &rule.os, &rule.env]
      .into_iter()
      .flatten()
      .any(|value| value.trim().is_empty() || value.starts_with('='))
    {
      bail!("A condition cannot be empty.");
    }
    Ok(rule)
  }

  fn conditions(&self) -> usize {
    [&self.host, &self.os, &self.env]
      .into_iter()
      .flatten()
      .count()
  }

  pub fn matches(&self, machine: &Machine) -> bool {
    // A rule of a newer version may only have conditions this one ignores.
    self.conditions() > 0
      && self
        .host
        .as_deref()
        .is_none_or(|pattern| wildcard_match(pattern, &machine.host))
      && self
        .os
        .as_deref()
        .is_none_or(|os| machine.systems.iter().any(|name| name == os))
      && self
        .env
        .as_deref()
        .is_none_or(|condition| match condition.split_once('=') {
          Some((name, value)) => (machine.env)(name).as_deref() == Some(value),
          None => (machine.env)(condition).is_some(),
        })
  }
}

impl fmt::Display for MatchRule {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let parts: Vec<String> = [("host", &self.host), ("os", &self.os), ("env", &self.env)]
      .into_iter()
      .filter_map(|(name, value)| value.as_ref().map(|value| format!("{name} {value}")))
      .collect();
    f.write_str(&parts.join(" and "))
  }
}

/// What the rules are compared with.
pub struct Machine {
  pub host: String,
  /// Kernel family and distribution, such as `linux` and `arch`.
  pub systems: Vec<String>,
  pub env: fn(&str) -> Option<String>,
}

impl Machine {
  pub fn current() -> &'static Self {
    static CURRENT: OnceLock<Machine> = OnceLock::new();
    CURRENT.get_or_init(|| Self {
      host: host_name(),
      systems: [
        Some(std::env::consts::OS.to_string()),
        distribution(&fs::read_to_string("/etc/os-release").unwrap_or_default()),
      ]
      .into_iter()
      .flatten()
      .collect(),
      env: |name| std::env::var(name).ok(),
    })
  }
}

/// Profiles whose rules match, best first: more conditions win, then the name.
pub fn matching_profiles(
  profiles: &HashMap<String, ProfileDef>,
  machine: &Machine,
) -> Vec<(String, MatchRule)> {
  let mut found: Vec<(String, MatchRule)> = profiles
    .iter()
    .filter_map(|(name, def)| {
      def
        .rules
        .iter()
        .filter(|rule| rule.matches(machine))
        .max_by_key(|rule| rule.conditions())
        .map(|rule| (name.clone(), rule.clone()))
    })
    .collect();
  found.sort_by(|(left_name, left), (right_name, right)| {
    right
      .conditions()
      .cmp(&left.conditions())
      .then_with(|| left_name.cmp(right_name))
  });
  found
}

fn host_name() -> String {
  Command::new("uname")
    .arg("-n")
    .output()
    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    .unwrap_or_default()
}

pub(crate) fn distribution(os_release: &str) -> Option<String> {
  os_release
    .lines()
    .find_map(|line| line.strip_prefix("ID="))
    .map(|id| id.trim().trim_matches(['"', '\'']).to_string())
}

/// `*` matches any text and `?` one character. Host names ignore case.
pub(crate) fn wildcard_match(pattern: &str, text: &str) -> bool {
  let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
  let text: Vec<char> = text.to_lowercase().chars().collect();
  let (mut p, mut t) = (0, 0);
  let mut star: Option<(usize, usize)> = None;

  while t < text.len() {
    if pattern.get(p) == Some(&'*') {
      star = Some((p, t));
      p += 1;
    } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
      p += 1;
      t += 1;
    } else if let Some((star_p, star_t)) = star {
      // Let the last star take one more character.
      star = Some((star_p, star_t + 1));
      p = star_p + 1;
      t = star_t + 1;
    } else {
      return false;
    }
  }
  pattern[p..].iter().all(|c| *c == '*')
}
