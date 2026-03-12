use std::process::Command;

fn mai_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mai"))
}

#[test]
fn test_help_command() {
    let output = mai_cmd().arg("--help").output().expect("Failed to execute");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AI tooling package manager"));
}

#[test]
fn test_list_command_empty() {
    let output = mai_cmd().arg("list").output().expect("Failed to execute");
    assert!(output.status.success());
}

#[test]
fn test_completions_bash() {
    let output = mai_cmd()
        .arg("completions")
        .arg("bash")
        .output()
        .expect("Failed to execute");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("_mai()"));
}

#[test]
fn test_completions_zsh() {
    let output = mai_cmd()
        .arg("completions")
        .arg("zsh")
        .output()
        .expect("Failed to execute");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("_mai()"));
}

#[test]
fn test_completions_fish() {
    let output = mai_cmd()
        .arg("completions")
        .arg("fish")
        .output()
        .expect("Failed to execute");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mai"));
}
