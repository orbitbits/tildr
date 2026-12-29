//! Recognizes files that should not reach Git in plaintext.

use std::{fs::File, io::Read, path::Path};

/// Larger files are read up to this size: credentials sit in small files.
const MAX_READ: u64 = 1024 * 1024;

const SECRET_NAMES: &[&str] = &[
  ".env",
  ".netrc",
  ".pgpass",
  ".git-credentials",
  "credentials.json",
  "id_rsa",
  "id_dsa",
  "id_ecdsa",
  "id_ed25519",
];

const SECRET_PATHS: &[&str] = &[".aws/credentials", ".kube/config", ".docker/config.json"];

/// Fixed prefix of a token and how many token characters must follow it.
const TOKENS: &[(&str, usize, &str)] = &[
  ("ghp_", 30, "GitHub token"),
  ("gho_", 30, "GitHub token"),
  ("ghs_", 30, "GitHub token"),
  ("github_pat_", 30, "GitHub token"),
  ("glpat-", 18, "GitLab token"),
  ("npm_", 30, "npm token"),
  ("xoxb-", 20, "Slack token"),
  ("xoxp-", 20, "Slack token"),
  ("sk_live_", 20, "Stripe key"),
  ("sk-ant-", 20, "Anthropic key"),
  ("AKIA", 16, "AWS access key"),
  ("AIza", 30, "Google API key"),
  ("AGE-SECRET-KEY-", 40, "age private key"),
];

/// Why the file looks like a secret, if it does. `relative` is its HOME path.
pub fn secret_reason(relative: &Path, file: &Path) -> Option<&'static str> {
  by_name(relative).or_else(|| {
    let mut content = Vec::new();
    File::open(file)
      .ok()?
      .take(MAX_READ)
      .read_to_end(&mut content)
      .ok()?;
    by_content(&String::from_utf8_lossy(&content))
  })
}

pub(crate) fn by_name(relative: &Path) -> Option<&'static str> {
  let name = relative.file_name()?.to_str()?;
  let example = ["example", "sample", "template", "dist"]
    .iter()
    .any(|suffix| name.ends_with(suffix));

  let known = SECRET_NAMES.contains(&name)
    || (name.starts_with(".env.") && !example)
    || SECRET_PATHS.iter().any(|path| relative == Path::new(path));
  known.then_some("file name used for credentials")
}

pub(crate) fn by_content(content: &str) -> Option<&'static str> {
  let private_key = content.lines().any(|line| {
    let line = line.trim();
    line.starts_with("-----BEGIN ")
      && (line.ends_with("PRIVATE KEY-----") || line.ends_with("PRIVATE KEY BLOCK-----"))
  });
  if private_key {
    return Some("private key");
  }

  TOKENS
    .iter()
    .find(|(prefix, length, _)| contains_token(content, prefix, *length))
    .map(|(_, _, reason)| *reason)
}

fn contains_token(content: &str, prefix: &str, length: usize) -> bool {
  let is_token_char = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
  content.match_indices(prefix).any(|(start, _)| {
    let isolated = !content[..start].ends_with(is_token_char);
    let rest = &content[start + prefix.len()..];
    isolated && rest.chars().take_while(|c| is_token_char(*c)).count() >= length
  })
}
