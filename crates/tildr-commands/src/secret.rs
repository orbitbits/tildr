use anyhow::{Result, bail};
use serde::Serialize;
use tildr_core::{CryptoMode, config::Config, context::Context};
use tildr_crypto::{EncryptManifest, EntryState, GpgIntegration, Recipient, detect_gpg_available};
use tildr_domain::SecretMode;
use tildr_fs::paths::resolve_home_path;
use tildr_ui::{color::Colorize, info, prompt::MinimalTheme, success, warn};

use crate::profile::Profiles;
use crate::utils::auto_commit::auto_commit;
use crate::utils::{secrets::add_to_gitignore, target::logical_home_candidates};
use tildr_utils::confirm::confirm;

pub fn run(ctx: &Context, mode: SecretMode) -> Result<()> {
  let needs_gpg = !matches!(
    mode,
    SecretMode::List | SecretMode::Status { verify: false, .. }
  );
  if needs_gpg && !detect_gpg_available() {
    bail!("gpg not found in PATH. Install gnupg first.");
  }

  let manifest = EncryptManifest::new(&ctx.repo_path);
  let gpg = GpgIntegration::new(&ctx.repo_path);

  match mode {
    SecretMode::Add { file } => {
      let source = resolve_home_path(&file, &ctx.home_path);
      if !source.exists() {
        bail!(
          "File not found: {} \nTry using tildr secret decrypt first to extract the files.",
          source.display()
        );
      }

      let relative = source
        .strip_prefix(&ctx.home_path)
        .map_err(|_| anyhow::anyhow!("File must be inside HOME directory"))?
        .to_string_lossy()
        .to_string();

      register(ctx, std::slice::from_ref(&relative))?;
      auto_commit(ctx, &format!("secret: add {}", relative));
    }

    SecretMode::List => {
      let entries = manifest.entries()?;
      if entries.is_empty() {
        info("No sensitive files registered. Use: tildr secret add <file>");
        return Ok(());
      }
      println!();
      println!("{}", "Sensitive files".cyan());
      println!("{}", "---------------".cyan());
      for entry in &entries {
        println!("  {}", entry);
      }
      println!();
    }

    SecretMode::Remove { file } => {
      let entries = manifest.entries()?;
      let candidates = logical_home_candidates(ctx, &file)?;
      let relative = candidates
        .iter()
        .map(|path| path.display().to_string())
        .find(|candidate| entries.contains(candidate))
        .unwrap_or_else(|| {
          candidates
            .first()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| file.clone())
        });
      let removed = manifest.remove(&relative)?;
      if !removed {
        bail!("File not in .tildr/encrypted-items: {}", relative);
      }
      info(&format!(
        "Removed from .tildr/encrypted-items: {}",
        relative
      ));

      let entries = manifest.entries()?;
      if entries.is_empty() {
        let bundle = gpg.bundle_path();
        if bundle.exists() {
          std::fs::remove_file(&bundle)?;
          info("Encrypted bundle removed (no more entries)");
        }
      } else {
        encrypt_bundle(ctx, &gpg, &entries)?;
        success("Encrypted bundle updated");
      }

      auto_commit(ctx, &format!("secret: remove {}", relative));
    }

    SecretMode::Status { json, verify } => status(ctx, json, verify)?,

    SecretMode::Encrypt => {
      let entries = manifest.entries()?;
      if entries.is_empty() {
        bail!("No files registered. Use: tildr secret add <file>");
      }
      encrypt_bundle(ctx, &gpg, &entries)?;
      success("Bundle encrypted successfully");
      auto_commit(ctx, "secret: re-encrypt");
    }

    SecretMode::Decrypt { force } => decrypt_bundle(ctx, force)?,
  }

  Ok(())
}

/// Encrypt files of HOME and keep their plaintext out of Git. Nothing is
/// committed here.
pub fn register(ctx: &Context, files: &[String]) -> Result<()> {
  let manifest = EncryptManifest::new(&ctx.repo_path);
  let gpg = GpgIntegration::new(&ctx.repo_path);

  // Encrypt first: the source only leaves Git once the bundle holds it.
  let mut entries = manifest.entries()?;
  for file in files {
    if !entries.contains(file) {
      entries.push(file.clone());
    }
  }
  encrypt_bundle(ctx, &gpg, &entries)?;
  success("Encrypted bundle updated");

  let profiles = Profiles::load(ctx)?;
  for file in files {
    manifest.add(file)?;
    info(&format!("Added to .tildr/encrypted-items: {file}"));

    let source = profiles.resolve(&ctx.repo_path, file);
    let git_path = source
      .strip_prefix(&ctx.repo_path)
      .map(|path| path.display().to_string())
      .unwrap_or_else(|_| file.clone());
    add_to_gitignore(&ctx.repo_path, std::slice::from_ref(&git_path))?;
    if ctx.config.git.operations_enabled()
      && ctx.repo_path.join(".git").is_dir()
      && git_untrack_if_tracked(&ctx.repo_path, &git_path)?
    {
      warn(&format!(
        "{git_path} was already committed. Earlier versions remain readable in the Git history; replace the secret if the repository was shared."
      ));
    }
  }
  Ok(())
}

#[derive(Serialize)]
struct SecretStatus {
  filepath: String,
  status: &'static str,
}

fn status(ctx: &Context, json: bool, verify: bool) -> Result<()> {
  let entries = EncryptManifest::new(&ctx.repo_path).entries()?;
  if entries.is_empty() {
    if json {
      println!("[]");
    } else {
      info("No sensitive files registered. Use: tildr secret add <file>");
    }
    return Ok(());
  }

  let gpg = GpgIntegration::new(&ctx.repo_path);
  let states: Vec<(String, EntryState)> = if verify && gpg.bundle_path().exists() {
    let bundle = gpg.decrypt(&entries, &ctx.home_path)?;
    entries
      .into_iter()
      .map(|entry| {
        let state = bundle.entry_state(&entry);
        (entry, state)
      })
      .collect()
  } else {
    gpg.entry_states(&entries, &ctx.home_path)?
  };
  let has = |wanted: EntryState| states.iter().any(|(_, state)| *state == wanted);

  if json {
    let report: Vec<SecretStatus> = states
      .iter()
      .map(|(entry, state)| SecretStatus {
        filepath: format!("~/{entry}"),
        status: match state {
          EntryState::Current => "current",
          EntryState::Changed => "changed",
          EntryState::Missing => "missing",
          EntryState::NotEncrypted => "not_encrypted",
        },
      })
      .collect();
    println!("{}", serde_json::to_string_pretty(&report)?);
  } else {
    let width = states
      .iter()
      .map(|(entry, _)| entry.chars().count())
      .max()
      .unwrap_or(0);
    for (entry, state) in &states {
      let label = match state {
        EntryState::Current => "encrypted".green(),
        EntryState::Changed if verify => "differs from the bundle".yellow(),
        EntryState::Changed => "changed after it was encrypted".yellow(),
        EntryState::Missing => "not in HOME".red(),
        EntryState::NotEncrypted => "not in the bundle".red(),
      };
      println!("~/{entry:<width$}  {label}");
    }
  }

  let mut hints = Vec::new();
  if has(EntryState::Missing) {
    hints.push("Restore the missing files with `tildr secret decrypt`.");
  }
  if has(EntryState::Changed) || has(EntryState::NotEncrypted) {
    hints.push("Update the bundle with `tildr secret encrypt`.");
  }
  if !hints.is_empty() {
    bail!("The secrets need attention. {}", hints.join(" "));
  }
  Ok(())
}

/// Restore the registered secrets to HOME. Local versions that differ are only
/// replaced with `force` or after confirmation.
pub fn decrypt_bundle(ctx: &Context, force: bool) -> Result<()> {
  let gpg = GpgIntegration::new(&ctx.repo_path);
  if !gpg.bundle_path().exists() {
    bail!("No encrypted bundle found. Use: tildr secret add <file>");
  }

  info("Decrypting bundle...");
  let entries = EncryptManifest::new(&ctx.repo_path).entries()?;
  let bundle = gpg.decrypt(&entries, &ctx.home_path)?;

  let conflicts = bundle.conflicts();
  let overwrite = conflicts.is_empty() || force || {
    warn("These files in HOME differ from the encrypted versions:");
    for file in &conflicts {
      println!("  ~/{}", file.display());
    }
    confirm(false, "Replace them with the encrypted versions? [y/N]: ").is_ok()
  };

  let written = bundle.install(&ctx.home_path, overwrite)?;
  success(&format!("{written} file(s) restored to HOME"));
  if !overwrite {
    info(&format!("{} local version(s) kept", conflicts.len()));
  }

  let lost: Vec<String> = bundle
    .link_only()
    .iter()
    .chain(bundle.missing())
    .map(|path| format!("  ~/{}", path.display()))
    .collect();
  if !lost.is_empty() {
    bail!(
      "The bundle does not hold the content of:\n{}\nOn a machine that still has these files, run `tildr secret encrypt` and `tildr sync`.",
      lost.join("\n")
    );
  }
  Ok(())
}

/// Update the manifest and the bundle after a registered file was renamed.
pub fn follow_rename(ctx: &Context, from: &str, to: &str) -> Result<()> {
  let manifest = EncryptManifest::new(&ctx.repo_path);
  if !manifest.rename(from, to)? {
    return Ok(());
  }

  let gpg = GpgIntegration::new(&ctx.repo_path);
  gpg.mark_stale()?;
  if let Err(err) = encrypt_bundle(ctx, &gpg, &manifest.entries()?) {
    warn(&format!(
      "The encrypted bundle still uses the old path ({err:#}). Run `tildr secret encrypt` to update it."
    ));
  }
  Ok(())
}

pub fn encrypt_bundle(ctx: &Context, gpg: &GpgIntegration, entries: &[String]) -> Result<()> {
  match ctx.config.crypto.mode {
    CryptoMode::Symmetric => gpg.encrypt(entries, &ctx.home_path, Recipient::Passphrase),
    CryptoMode::Asymmetric => {
      let key = resolve_gpg_key(ctx, gpg)?;
      gpg.encrypt(entries, &ctx.home_path, Recipient::Key(&key))
    }
  }
}

fn resolve_gpg_key(ctx: &Context, gpg: &GpgIntegration) -> Result<String> {
  if !ctx.config.crypto.gpg_key.is_empty() {
    return Ok(ctx.config.crypto.gpg_key.clone());
  }

  let keys = gpg.list_secret_keys()?;

  if keys.is_empty() {
    bail!(
      "No GPG secret keys found.\nCreate one with: gpg --gen-key\nThen set [crypto].gpg_key in config.toml"
    );
  }

  if keys.len() == 1 {
    let (key_id, uid) = &keys[0];
    info(&format!("Using GPG key: {} ({})", uid, key_id));
    save_gpg_key_to_config(key_id)?;
    return Ok(key_id.clone());
  }

  let items: Vec<String> = keys
    .iter()
    .map(|(id, uid)| format!("{} ({})", uid, id))
    .collect();

  println!();
  let selection = dialoguer::Select::with_theme(&MinimalTheme)
    .with_prompt("Select GPG key to use")
    .items(&items)
    .default(0)
    .interact_opt()?;

  match selection {
    Some(i) => {
      let (key_id, _) = &keys[i];
      save_gpg_key_to_config(key_id)?;
      Ok(key_id.clone())
    }
    None => std::process::exit(130),
  }
}

fn save_gpg_key_to_config(key_id: &str) -> Result<()> {
  let mut config = Config::load()?;
  config.crypto.gpg_key = key_id.to_string();
  config.save()?;
  info(&format!("GPG key saved to config: {}", key_id));
  Ok(())
}

/// Returns whether the file was tracked.
fn git_untrack_if_tracked(repo_path: &std::path::Path, relative: &str) -> Result<bool> {
  let git_dir = repo_path.join(".git");
  let git_dir_arg = format!("--git-dir={}", git_dir.display());
  let work_tree_arg = format!("--work-tree={}", repo_path.display());

  let output = tildr_git::git_command()
    .args([
      &git_dir_arg,
      &work_tree_arg,
      "ls-files",
      "--error-unmatch",
      relative,
    ])
    .output()?;

  let tracked = output.status.success();
  if tracked {
    let rm_output = tildr_git::git_command()
      .args([&git_dir_arg, &work_tree_arg, "rm", "--cached", relative])
      .output()?;

    if !rm_output.status.success() {
      bail!(
        "git rm --cached failed: {}",
        String::from_utf8_lossy(&rm_output.stderr)
      );
    }
  }

  Ok(tracked)
}
