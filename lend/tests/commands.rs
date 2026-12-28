use std::path::PathBuf;
use std::{env, fs, process};

use lend::date::Date;

/// The loans of one test, in a file of its own.
struct Lender(PathBuf);

impl Lender {
    fn new(test: &str) -> Lender {
        let file = env::temp_dir().join(format!("lend-{}-{test}", process::id()));
        let _ = fs::remove_file(&file);
        Lender(file)
    }

    /// Runs a command on a day, and gives what it printed or its error.
    fn on(&self, day: &str, args: &[&str]) -> Result<String, String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let mut out = Vec::new();
        lend::run(&args, &self.0, Date::parse(day).unwrap(), &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }
}

impl Drop for Lender {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn the_list_shows_what_is_out() {
    let lender = Lender::new("list");
    assert_eq!(lender.on("2026-11-06", &["list"]).unwrap(), "");
    lender.on("2026-11-06", &["out", "drill", "Anna"]).unwrap();
    lender
        .on("2026-11-09", &["out", "step ladder", "Omar"])
        .unwrap();
    assert_eq!(
        lender.on("2026-11-10", &["list"]).unwrap(),
        "drill: Anna, since 2026-11-06\nstep ladder: Omar, since 2026-11-09\n"
    );
}

#[test]
fn a_thing_that_is_back_can_be_lent_again() {
    let lender = Lender::new("back");
    lender.on("2026-11-06", &["out", "drill", "Anna"]).unwrap();
    lender.on("2026-11-08", &["back", "drill"]).unwrap();
    assert_eq!(lender.on("2026-11-08", &["list"]).unwrap(), "");
    lender.on("2026-11-09", &["out", "drill", "Omar"]).unwrap();
    assert_eq!(
        lender.on("2026-11-09", &["list"]).unwrap(),
        "drill: Omar, since 2026-11-09\n"
    );
}

#[test]
fn a_refused_command_changes_nothing() {
    let lender = Lender::new("refused");
    lender.on("2026-11-06", &["out", "drill", "Anna"]).unwrap();
    for (args, message) in [
        (
            vec!["out", "drill", "Omar"],
            "drill is already lent to Anna",
        ),
        (
            vec!["out", "saw\tblade", "Omar"],
            "a name can't be empty or hold a tab or a line break",
        ),
        (vec!["back", "saw"], "saw is not lent to anyone"),
        (
            vec!["lost", "drill"],
            "usage: lend out THING PERSON | lend back THING | lend list",
        ),
    ] {
        assert_eq!(lender.on("2026-11-07", &args).unwrap_err(), message);
    }
    assert_eq!(
        lender.on("2026-11-07", &["list"]).unwrap(),
        "drill: Anna, since 2026-11-06\n"
    );
}

#[test]
fn a_file_that_holds_something_else_is_named() {
    let lender = Lender::new("damaged");
    fs::write(&lender.0, "drill\tAnna\t2026-11-06\nshopping list\n").unwrap();
    let message = lender.on("2026-11-07", &["list"]).unwrap_err();
    assert_eq!(
        message,
        format!("{}: line 2 is not a loan", lender.0.display())
    );
}
