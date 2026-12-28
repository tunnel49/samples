use std::path::PathBuf;
use std::process::ExitCode;
use std::time::SystemTime;
use std::{env, io};

use lend::date::Date;

fn main() -> ExitCode {
    let Some(file) = loans_file() else {
        eprintln!("lend: set LEND_FILE or HOME, so that the loans have a place");
        return ExitCode::FAILURE;
    };
    let args: Vec<String> = env::args().skip(1).collect();
    let today = Date::from_time(SystemTime::now());
    match lend::run(&args, &file, today, &mut io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("lend: {message}");
            ExitCode::FAILURE
        }
    }
}

fn loans_file() -> Option<PathBuf> {
    match env::var_os("LEND_FILE") {
        Some(file) => Some(file.into()),
        None => env::var_os("HOME").map(|home| PathBuf::from(home).join(".lend")),
    }
}
