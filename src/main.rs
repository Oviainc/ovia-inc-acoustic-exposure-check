use acoustic_exposure_check::{features_json, read_wav};
use std::process::ExitCode;

fn usage() -> &'static str {
    "usage: acoustic-exposure-check features <recording.wav> [--out features.json]"
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 || args[1] != "features" {
        eprintln!("{}", usage());
        return ExitCode::from(2);
    }
    let path = &args[2];
    let mut out_path: Option<String> = None;
    let mut i = 3;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_path = Some(args[i + 1].clone());
            i += 2;
        } else {
            eprintln!("unknown argument: {}", args[i]);
            eprintln!("{}", usage());
            return ExitCode::from(2);
        }
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let wav = match read_wav(&bytes) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("cannot parse {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let json = features_json(&wav);
    match out_path {
        Some(p) => match std::fs::write(&p, &json) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("cannot write {p}: {e}");
                ExitCode::from(2)
            }
        },
        None => {
            println!("{json}");
            ExitCode::SUCCESS
        }
    }
}
