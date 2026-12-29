use std::{
  cmp::Reverse,
  collections::{BTreeMap, HashMap},
};

use anyhow::Result;
use console::style;
use serde::Serialize;
use tildr_core::context::Context;
use tildr_utils::fs::format_size;

#[derive(Serialize)]
struct Stats {
  files: usize,
  total_size: u64,
  largest: Option<Largest>,
  extensions: BTreeMap<String, usize>,
}

#[derive(Serialize)]
struct Largest {
  filepath: String,
  size: u64,
}

pub fn run(ctx: &Context, json: bool) -> Result<()> {
  let entries = tildr_repo::scatildr_repo(&ctx.repo_path)?;

  let mut total_size: u64 = 0;
  let mut largest_size: u64 = 0;
  let mut largest_name = String::new();
  let mut extensions: HashMap<String, usize> = HashMap::new();

  for entry in &entries {
    if let Ok(meta) = std::fs::metadata(&entry.repo_path) {
      let size = meta.len();
      total_size += size;
      if size > largest_size {
        largest_size = size;
        largest_name = entry.relative.display().to_string();
      }
    }
    if let Some(ext) = entry.relative.extension().and_then(|e| e.to_str()) {
      *extensions.entry(ext.to_string()).or_insert(0) += 1;
    }
  }

  if json {
    let stats = Stats {
      files: entries.len(),
      total_size,
      largest: (!largest_name.is_empty()).then(|| Largest {
        filepath: format!("~/{largest_name}"),
        size: largest_size,
      }),
      extensions: extensions.into_iter().collect(),
    };
    println!("{}", serde_json::to_string_pretty(&stats)?);
    return Ok(());
  }

  println!("{} {}", style("Managed files:").bold(), entries.len());
  println!(
    "{} {}",
    style("Total size:").bold(),
    format_size(total_size)
  );
  if !largest_name.is_empty() {
    println!(
      "{} {} ({})",
      style("Largest:").bold(),
      largest_name,
      format_size(largest_size)
    );
  }

  if !extensions.is_empty() {
    let mut exts: Vec<_> = extensions.into_iter().collect();
    exts.sort_by_key(|entry| Reverse(entry.1));
    let display: Vec<_> = exts
      .iter()
      .take(6)
      .map(|(ext, count)| format!(".{} ({})", ext, count))
      .collect();
    println!("{} {}", style("By extension:").bold(), display.join(", "));
  }

  Ok(())
}
