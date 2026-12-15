mod layers;

use std::process::{Command, ExitCode};

const USAGE: &str = "usage: cargo xtask <lint|layers>";

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let passed = match task.as_str() {
        "lint" => run_lint(),
        "layers" => layers::check(),
        _ => {
            eprintln!("{USAGE}");
            false
        }
    };
    if passed {
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}

fn run_lint() -> bool {
    let steps: [(&str, &[&str]); 4] = [
        ("cargo", &["fmt", "--all", "--check"]),
        (
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        ("ast-grep", &["scan", "--error"]),
        ("ast-grep", &["test", "--skip-snapshot-tests"]),
    ];
    let commands_passed = steps.iter().all(|(program, args)| run_step(program, args));
    commands_passed && layers::check()
}

fn run_step(program: &str, args: &[&str]) -> bool {
    eprintln!("$ {program} {}", args.join(" "));
    Command::new(program)
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}
