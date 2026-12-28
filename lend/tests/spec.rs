//! Runs `lending.feature`. `lending-v0.txt` lists the words of `lending v0`, and here is the code behind them.
//! This is a proof of concept: the spec is what lasts.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, process};

use dialekt::{Data, Module, Part, Scene, Vocabulary, With};
use lend::date::Date;
use lend::loans::{Loan, Loans};
use yaml_serde::{Mapping, Value};

#[test]
fn the_spec_holds() {
    let spec = include_str!("../lending.feature");
    let outcomes = dialekt::run(&[&Data, &Lending], spec)
        .unwrap_or_else(|mistakes| panic!("the spec can't be read: {mistakes:#?}"));
    let scenarios = spec.lines().filter(|l| l.contains("Scenario:")).count();
    assert_eq!(outcomes.len(), scenarios);
    let failed: Vec<String> = outcomes
        .iter()
        .filter(|o| o.stopped.is_some())
        .map(|o| o.to_string())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

struct Lending;

impl Module for Lending {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        let words = include_str!("lending-v0.txt");
        vec![Vocabulary::new("lending", "v0", words)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        static SCENARIOS: AtomicUsize = AtomicUsize::new(0);
        let n = SCENARIOS.fetch_add(1, Ordering::Relaxed);
        let file = env::temp_dir().join(format!("lend-spec-{}-{n}", process::id()));
        Ok(Box::new(Scenario {
            file,
            answers: Vec::new(),
        }))
    }
}

/// One scenario, with a file of loans of its own. A loan is known by its thing, and an answer by its number.
struct Scenario {
    file: PathBuf,
    /// Why each try was refused, if it was.
    answers: Vec<Option<String>>,
}

impl Scenario {
    fn lend(&self, thing: &str, person: &str, since: &str) -> Result<(), String> {
        let mut loans = Loans::read(&self.file)?;
        loans.add(Loan {
            thing: thing.to_string(),
            person: person.to_string(),
            since: day(since)?,
        })?;
        loans.write(&self.file)
    }

    fn give_back(&self, thing: &str) -> Result<(), String> {
        let mut loans = Loans::read(&self.file)?;
        loans.remove(thing)?;
        loans.write(&self.file)
    }

    fn answer(&mut self, tried: Result<(), String>) -> Part {
        self.answers.push(tried.err());
        Part::Thing((self.answers.len() - 1).to_string())
    }
}

impl Scene for Scenario {
    fn introduce(&mut self, _: &str, kind: &str, with: &With) -> Result<String, String> {
        if kind != "loan" {
            return Err(format!("only a step gives an {kind}"));
        }
        let property = |name: &str| text(with.get(name).ok_or(format!("a loan needs a {name}"))?);
        let thing = property("thing")?;
        self.lend(thing, property("person")?, property("since")?)?;
        Ok(thing.to_string())
    }

    fn act(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        match (pattern, args) {
            ("the stored loans are: <seq>", [Part::Value(Value::Sequence(rows))]) => {
                let mut lines = String::new();
                for row in rows {
                    let field = |name: &str| row[name].as_str().ok_or(format!("no {name}"));
                    let (thing, person, since) =
                        (field("thing")?, field("person")?, field("since")?);
                    lines += &format!("{thing}\t{person}\t{since}\n");
                }
                fs::write(&self.file, lines).map_err(|e| e.to_string())?;
                Ok(None)
            }
            ("<loan> ends", [Part::Thing(thing)]) => {
                self.give_back(thing)?;
                Ok(None)
            }
            ("the loans are read -> <seq>", []) => {
                let loans = Loans::read(&self.file)?;
                let rows = loans.iter().map(row).collect();
                Ok(Some(Part::Value(Value::Sequence(rows))))
            }
            ("we try to lend <str> to <str> on <str> -> <answer>", [thing, person, since]) => {
                let since = text(since)?;
                // A day that isn't one is a mistake in the spec, not an answer of lend's.
                day(since)?;
                let tried = self.lend(text(thing)?, text(person)?, since);
                Ok(Some(self.answer(tried)))
            }
            ("we try to give back <str> -> <answer>", [thing]) => {
                let tried = self.give_back(text(thing)?);
                Ok(Some(self.answer(tried)))
            }
            _ => Err(format!("nobody does {pattern:?}")),
        }
    }

    fn read(&mut self, _: &str, kind: &str, property: &str, id: &str) -> Result<Part, String> {
        if kind == "loan" {
            let loans = Loans::read(&self.file)?;
            let loan = loans.iter().find(|l| l.thing == id);
            let loan = loan.ok_or(format!("the loan of {id} has ended"))?;
            return Ok(Part::Value(row(loan)[property].clone()));
        }
        let i: usize = id.parse().map_err(|_| format!("no answer {id}"))?;
        let reason = &self.answers[i];
        match property {
            "refused" => Ok(Part::Value(reason.is_some().into())),
            _ => match reason {
                Some(reason) => Ok(Part::Value(reason.as_str().into())),
                None => Err("nothing was refused, so there is no reason".to_string()),
            },
        }
    }

    fn end(&mut self) -> Result<(), String> {
        if self.file.exists() {
            fs::remove_file(&self.file).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

fn text(part: &Part) -> Result<&str, String> {
    match part {
        Part::Value(Value::String(text)) => Ok(text),
        other => Err(format!("{other:?} isn't a text")),
    }
}

fn day(text: &str) -> Result<Date, String> {
    Date::parse(text).ok_or(format!("{text} is not a day"))
}

fn row(loan: &Loan) -> Value {
    let fields = [
        ("thing", loan.thing.clone()),
        ("person", loan.person.clone()),
        ("since", loan.since.to_string()),
    ];
    let row: Mapping = fields
        .into_iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect();
    Value::Mapping(row)
}
