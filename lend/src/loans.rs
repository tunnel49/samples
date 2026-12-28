use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::date::Date;

pub struct Loan {
    pub thing: String,
    pub person: String,
    pub since: Date,
}

/// The things that are out, in the order they were lent.
pub struct Loans(Vec<Loan>);

impl Loans {
    /// Reads the loans. A file that doesn't exist holds none.
    pub fn read(file: &Path) -> Result<Loans, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", file.display())),
        };
        let mut loans = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let loan = parse(line)
                .ok_or_else(|| format!("{}: line {} is not a loan", file.display(), i + 1))?;
            loans.push(loan);
        }
        Ok(Loans(loans))
    }

    pub fn write(&self, file: &Path) -> Result<(), String> {
        let text: String = self
            .iter()
            .map(|l| format!("{}\t{}\t{}\n", l.thing, l.person, l.since))
            .collect();
        fs::write(file, text).map_err(|e| format!("{}: {e}", file.display()))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Loan> {
        self.0.iter()
    }

    pub fn add(&mut self, loan: Loan) -> Result<(), String> {
        for name in [&loan.thing, &loan.person] {
            if name.is_empty() || name.contains(['\t', '\n', '\r']) {
                return Err("a name can't be empty or hold a tab or a line break".to_string());
            }
        }
        if let Some(l) = self.iter().find(|l| l.thing == loan.thing) {
            return Err(format!("{} is already lent to {}", l.thing, l.person));
        }
        self.0.push(loan);
        Ok(())
    }

    pub fn remove(&mut self, thing: &str) -> Result<(), String> {
        let i = self
            .iter()
            .position(|l| l.thing == thing)
            .ok_or_else(|| format!("{thing} is not lent to anyone"))?;
        self.0.remove(i);
        Ok(())
    }
}

fn parse(line: &str) -> Option<Loan> {
    let fields: Vec<&str> = line.split('\t').collect();
    let [thing, person, since] = fields[..] else {
        return None;
    };
    Some(Loan {
        thing: thing.to_string(),
        person: person.to_string(),
        since: Date::parse(since)?,
    })
}
