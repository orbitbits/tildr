use std::process::{Command, Stdio};

#[test]
fn closed_pipe_is_not_a_panic() {
  let mut child = Command::new(env!("CARGO_BIN_EXE_tildr"))
    .args(["completions", "bash"])
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
  drop(child.stdout.take());

  let output = child.wait_with_output().unwrap();
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(!stderr.contains("panicked"), "{stderr}");
}
