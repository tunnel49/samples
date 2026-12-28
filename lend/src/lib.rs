pub mod date;
pub mod loans;

use std::io::Write;
use std::path::Path;

use date::Date;
use loans::{Loan, Loans};

const USAGE: &str = "usage: lend out THING PERSON | lend back THING | lend list";

/// Runs one command. An error is the message to show.
pub fn run(args: &[String], file: &Path, today: Date, out: &mut dyn Write) -> Result<(), String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut loans = Loans::read(file)?;
    match args[..] {
        ["out", thing, person] => {
            loans.add(Loan {
                thing: thing.to_string(),
                person: person.to_string(),
                since: today,
            })?;
            loans.write(file)
        }
        ["back", thing] => {
            loans.remove(thing)?;
            loans.write(file)
        }
        ["list"] => {
            for loan in loans.iter() {
                writeln!(out, "{}: {}, since {}", loan.thing, loan.person, loan.since)
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        }
        _ => Err(USAGE.to_string()),
    }
}
