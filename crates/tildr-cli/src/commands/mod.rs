use clap::Subcommand;

mod add;
mod adopt;
mod apply;
mod backup;
mod cat;
mod clean;
pub(crate) mod complete;
mod completions;
mod config;
mod convert;
mod del;
mod diff;
mod doctor;
mod edit;
mod exclude;
mod git;
mod group;
mod hook;
mod import;
mod info;
mod init;
mod list;
mod log;
mod mv;
mod open;
mod profile;
mod prune;
mod repo;
mod restore;
mod secret;
mod snapshot;
mod source_path;
mod stats;
mod status;
mod suggest;
mod sync;
mod undo;
mod unlink;
mod why;

#[derive(Subcommand, Debug, Clone)]
pub enum CliCommands {
  Init(init::Command),
  Add(add::Command),
  Restore(restore::Command),
  Unlink(unlink::Command),
  List(list::Command),
  Apply(apply::Command),
  Repo(repo::Command),
  Cat(cat::Command),
  Clean(clean::Command),
  Completions(completions::Command),
  Status(status::Command),
  Doctor(doctor::Command),
  Edit(edit::Command),
  Secret(secret::Command),
  Info(info::Command),
  Git(git::Command),
  Del(del::Command),
  Sync(sync::Command),
  Import(import::Command),
  Mv(mv::Command),
  Exclude(exclude::Command),
  Open(open::Command),
  Stats(stats::Command),
  Backup(backup::Command),
  Suggest(suggest::Command),
  Snapshot(snapshot::Command),
  SourcePath(source_path::Command),
  Group(group::Command),
  Profile(profile::Command),
  Diff(diff::Command),
  Adopt(adopt::Command),
  Prune(prune::Command),
  Undo(undo::Command),
  Log(log::Command),
  Why(why::Command),
  Config(config::Command),
  Hook(hook::Command),
}
