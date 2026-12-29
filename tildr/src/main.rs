// (c) 2026 OrbitBits. All rights reserved.
//! Entry point for command-line application.

use anyhow::Result;

/// MAIN
fn main() -> Result<()> {
  exit_quietly_on_closed_pipe();
  disable_color_if_needed();

  let command = tildr_cli::parse();
  tildr_commands::dispatch(command)
}

/// Disable all color terminal
fn disable_color_if_needed() {
  if std::env::var("NO_COLOR").is_ok() {
    return;
  }

  if let Ok(config) = tildr_core::config::Config::load()
    && !config.core.color
  {
    unsafe {
      std::env::set_var("NO_COLOR", "1");
    }
  }
}

/// `tildr list | head` closes the pipe early. Rust ignores SIGPIPE, so the next
/// write would panic; restore the default and end like other command-line tools.
/// A terminal keeps the Rust behavior, because the pager handles its own pipe.
#[cfg(unix)]
fn exit_quietly_on_closed_pipe() {
  use std::io::IsTerminal;

  if !std::io::stdout().is_terminal() {
    // SAFETY: called at startup, before any thread exists, with a valid signal
    // and the default disposition.
    unsafe {
      libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
  }
}

#[cfg(not(unix))]
fn exit_quietly_on_closed_pipe() {}
