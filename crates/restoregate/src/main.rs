use restoregate::run_demo;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut out: Option<PathBuf> = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "demo" => {}
            "--out" => {
                let Some(path) = args.next() else {
                    eprintln!("--out requires a path");
                    return ExitCode::from(2);
                };
                out = Some(PathBuf::from(path));
            }
            "--help" | "-h" => {
                println!("restoregate demo [--out report.json]");
                println!("Runs the local false-pass demo and exits 0 only when:");
                println!("  - the naive withdraw still succeeds after persistent expiry");
                println!("  - RestoreGate fails that archived share entry");
                println!("  - the fixed vault stays live across the same ledger jump");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument: {other}");
                return ExitCode::from(2);
            }
        }
    }

    let report = run_demo();
    let json = serde_json::to_string_pretty(&report).expect("serialize report");
    println!("{json}");

    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("failed to create {}: {err}", parent.display());
                return ExitCode::from(1);
            }
        }
        if let Err(err) = fs::write(&path, json) {
            eprintln!("failed to write {}: {err}", path.display());
            return ExitCode::from(1);
        }
    }

    let buggy_caught = report.buggy.naive_test_passed && !report.buggy.restoregate_passed;
    let fixed_ok = report.fixed.naive_test_passed && report.fixed.restoregate_passed;
    if buggy_caught && fixed_ok {
        ExitCode::SUCCESS
    } else {
        eprintln!("demo did not produce the expected false-pass / gate result");
        ExitCode::from(1)
    }
}
