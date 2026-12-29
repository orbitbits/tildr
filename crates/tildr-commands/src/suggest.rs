use std::{collections::HashMap, io::IsTerminal};

use anyhow::{Result, bail};
use console::style;
use dialoguer::MultiSelect;
use tildr_core::context::Context;
use tildr_ui::prompt::MinimalTheme;

use crate::add::{self, AddArgs};

pub fn run(ctx: &Context, add: bool) -> Result<()> {
  let entries = tildr_repo::scatildr_repo(&ctx.repo_path)?;

  let managed: std::collections::HashSet<_> = entries.iter().map(|e| e.relative.clone()).collect();

  let mut suggestions: HashMap<&str, Vec<String>> = HashMap::new();

  let common_files: &[(&str, &[&str])] = &[
    (
      "Shell",
      &[
        ".bashrc",
        ".zshrc",
        ".bash_profile",
        ".profile",
        ".zshenv",
        ".config/starship.toml",
      ],
    ),
    ("Editor", &[".vimrc", ".editorconfig"]),
    ("Git", &[".gitconfig", ".gitignore_global"]),
    ("Terminal", &[".tmux.conf", ".inputrc", ".wezterm.lua"]),
    ("Tools", &[".fzf.zsh", ".ripgreprc", ".fdignore"]),
  ];

  let common_dirs: &[(&str, &[&str])] = &[
    (
      "Editor",
      &[".config/nvim", ".vscode", ".config/helix", ".config/zed"],
    ),
    (
      "Terminal",
      &[
        ".config/alacritty",
        ".config/kitty",
        ".config/wezterm",
        ".config/foot",
        ".config/ghostty",
        ".config/zellij",
        ".config/tmux",
      ],
    ),
    ("Shell", &[".config/fish", ".config/zsh"]),
    (
      "Tools",
      &[
        ".config/rofi",
        ".config/dunst",
        ".config/hypr",
        ".config/sway",
        ".config/i3",
        ".config/mise",
        ".config/bat",
        ".config/lazygit",
        ".config/yazi",
      ],
    ),
    (
      "DE",
      &[
        ".config/gtk-3.0",
        ".config/qt5ct",
        ".config/electron-flags.conf",
      ],
    ),
  ];

  for (category, files) in common_files {
    for file in *files {
      let path = ctx.home_path.join(file);
      if path.exists() && !managed.contains(std::path::Path::new(file)) {
        suggestions
          .entry(*category)
          .or_default()
          .push(file.to_string());
      }
    }
  }

  for (category, dirs_list) in common_dirs {
    for dir in *dirs_list {
      let logical_dir = std::path::Path::new(dir);
      let path = ctx.home_path.join(dir);
      if path.exists() && !managed.iter().any(|entry| entry.starts_with(logical_dir)) {
        suggestions
          .entry(*category)
          .or_default()
          .push(dir.to_string());
      }
    }
  }

  if suggestions.is_empty() {
    println!(
      "{}",
      style("No suggestions. Everything looks managed!").green()
    );
    return Ok(());
  }

  let mut sorted: Vec<_> = suggestions.into_iter().collect();
  sorted.sort_by_key(|(cat, _)| cat.to_string());

  if add {
    return choose_and_add(ctx, &sorted);
  }

  println!("{}", style("Suggested files in $HOME:").bold());
  println!();

  for (category, files) in &sorted {
    let display: Vec<_> = files.iter().map(|f| style(f).cyan().to_string()).collect();
    println!(
      "  {:<14} {}",
      style(format!("{}:", category)).bold(),
      display.join(", ")
    );
  }

  println!();
  println!(
    "{}",
    style("Run `tildr add <file>` to manage them, or `tildr suggest --add` to choose.").dim()
  );

  Ok(())
}

fn choose_and_add(ctx: &Context, suggestions: &[(&str, Vec<String>)]) -> Result<()> {
  if !std::io::stdin().is_terminal() {
    bail!("`tildr suggest --add` needs a terminal. Use `tildr add <file>` in scripts.");
  }

  let (labels, paths): (Vec<String>, Vec<&String>) = suggestions
    .iter()
    .flat_map(|(category, files)| {
      files
        .iter()
        .map(move |file| (format!("~/{file} ({category})"), file))
    })
    .unzip();
  let chosen = MultiSelect::with_theme(&MinimalTheme)
    .with_prompt("Files to add (space selects, enter confirms)")
    .items(&labels)
    .interact_opt()?
    .unwrap_or_default();
  if chosen.is_empty() {
    println!("{}", style("Nothing selected.").dim());
    return Ok(());
  }

  add::run(
    ctx,
    AddArgs {
      paths: Some(
        chosen
          .iter()
          .map(|index| ctx.home_path.join(paths[*index]).display().to_string())
          .collect(),
      ),
      ..Default::default()
    },
  )
}
