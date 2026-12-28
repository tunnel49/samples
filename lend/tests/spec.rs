//! Runs `lending.feature`. `lending.yaml` says what its sentences mean and which function here each of them calls.
//! This is a proof of concept: the spec is what lasts.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, process};

use dialekt::{Code, Data, Part, texts};
use lend::date::Date;
use lend::loans::{Loan, Loans};
use yaml_serde::{Mapping, Value};

fn lending() -> Code<Lender> {
    Code::new(include_str!("../lending.yaml"), Lender::new)
        .introduces("lend", Lender::lend)
        .acts("store", Lender::store)
        .acts("end", Lender::end)
        .gives("read_loans", Lender::read_loans)
        .gives("try_to_lend", Lender::try_to_lend)
        .gives("try_to_give_back", Lender::try_to_give_back)
        .reads("read_answer", Lender::read_answer)
}

/// One scenario, with a file of loans of its own. A loan is known by its thing, and an answer by its number.
struct Lender {
    file: PathBuf,
    /// Why each try was refused, if it was.
    answers: Vec<Option<String>>,
}

impl Lender {
    fn new() -> Lender {
        static SCENARIOS: AtomicUsize = AtomicUsize::new(0);
        let n = SCENARIOS.fetch_add(1, Ordering::Relaxed);
        let file = env::temp_dir().join(format!("lend-spec-{}-{n}", process::id()));
        Lender {
            file,
            answers: Vec::new(),
        }
    }

    fn lend(&mut self, with: &[Part]) -> Result<String, String> {
        let [thing, person, since] = texts(with)?;
        self.add(thing, person, day(since)?)?;
        Ok(thing.to_string())
    }

    fn store(&mut self, with: &[Part]) -> Result<(), String> {
        let [Part::Value(rows)] = with else {
            return Err("a list belongs here".to_string());
        };
        let mut lines = String::new();
        for row in rows.as_sequence().into_iter().flatten() {
            let field = |name: &str| row[name].as_str().ok_or(format!("no {name}"));
            lines += &format!(
                "{}\t{}\t{}\n",
                field("thing")?,
                field("person")?,
                field("since")?
            );
        }
        fs::write(&self.file, lines).map_err(|e| e.to_string())
    }

    fn end(&mut self, with: &[Part]) -> Result<(), String> {
        self.remove(with[0].text()?)
    }

    fn read_loans(&mut self, _: &[Part]) -> Result<Part, String> {
        let row = |loan: &Loan| {
            let fields = [
                ("thing", loan.thing.clone()),
                ("person", loan.person.clone()),
                ("since", loan.since.to_string()),
            ];
            Value::Mapping(
                fields
                    .into_iter()
                    .map(|(k, v)| (k.into(), v.into()))
                    .collect::<Mapping>(),
            )
        };
        Ok(Part::Value(Value::Sequence(
            Loans::read(&self.file)?.iter().map(row).collect(),
        )))
    }

    fn try_to_lend(&mut self, with: &[Part]) -> Result<Part, String> {
        let [thing, person, since] = texts(with)?;
        let tried = self.add(thing, person, day(since)?);
        Ok(self.answer(tried))
    }

    fn try_to_give_back(&mut self, with: &[Part]) -> Result<Part, String> {
        let [thing] = texts(with)?;
        let tried = self.remove(thing);
        Ok(self.answer(tried))
    }

    fn read_answer(&mut self, with: &[Part]) -> Result<Part, String> {
        let [answer, field] = texts(with)?;
        let why = &self.answers[answer.parse::<usize>().map_err(|e| e.to_string())?];
        match field {
            "refused" => Ok(Part::Value(why.is_some().into())),
            _ => why
                .clone()
                .map(|w| Part::Value(w.into()))
                .ok_or("it wasn't refused".to_string()),
        }
    }

    fn add(&self, thing: &str, person: &str, since: Date) -> Result<(), String> {
        let mut loans = Loans::read(&self.file)?;
        loans.add(Loan {
            thing: thing.to_string(),
            person: person.to_string(),
            since,
        })?;
        loans.write(&self.file)
    }

    fn remove(&self, thing: &str) -> Result<(), String> {
        let mut loans = Loans::read(&self.file)?;
        loans.remove(thing)?;
        loans.write(&self.file)
    }

    fn answer(&mut self, tried: Result<(), String>) -> Part {
        self.answers.push(tried.err());
        Part::Thing((self.answers.len() - 1).to_string())
    }
}

impl Drop for Lender {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.file);
    }
}

fn day(text: &str) -> Result<Date, String> {
    Date::parse(text).ok_or(format!("{text} is not a day"))
}

#[test]
fn the_spec_holds() {
    let spec = include_str!("../lending.feature");
    let lending = lending();
    let outcomes = dialekt::run(&[&Data, &lending], spec)
        .unwrap_or_else(|m| panic!("the spec can't be read: {m:#?}"));
    assert_eq!(outcomes.len(), spec.matches("Scenario:").count());
    let failed: Vec<String> = outcomes
        .iter()
        .filter(|o| o.stopped.is_some())
        .map(|o| o.to_string())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
