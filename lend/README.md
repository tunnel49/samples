# lend

`lend` remembers what you have lent to whom.

```
$ lend out drill Anna
$ lend out "step ladder" Omar
$ lend list
drill: Anna, since 2026-11-06
step ladder: Omar, since 2026-11-06
$ lend back drill
```

A thing is lent to one person at a time. The loans are in the file that `LEND_FILE` names, or else in `.lend` in your
home folder: one line for each loan, with tabs between the thing, the person and the day. Days are in UTC.

- `lending.feature` is the spec: what `lend` does today, in [dialekt](https://github.com/tunnel49/dialekt). A Task changes it.
- `src/lib.rs` holds the commands, `src/loans.rs` the loans and their file, and `src/date.rs` the days.
- `lending.yaml` says what the sentences of the spec mean. `tests/spec.rs` runs the spec with the code behind them, a
  proof of concept.
- Rust. The command uses the standard library only, and the tests also dialekt. Run them with `cargo test`.
