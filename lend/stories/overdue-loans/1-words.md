---
type: Task
kind: Language
story: story.md
---
# The spec can speak of due days and overdue loans

**What it gives the Story:** the sentences that its other two Tasks are written in.

## The words
In [lending.yaml](../../lending.yaml). What isn't mentioned stays as it is.

New:

```yaml
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}

actions:
  - sentence: we try to lend <thing> to <person> on <day> due on <due_day:day>
    gives: answer
    means: Makes a loan from the first day with the second as its due day, unless lend refuses it.
    calls: try_to_lend_with_due_day(thing, person, day, due_day)
  - sentence: the overdue loans on <day> are read
    gives: seq(row)
    means: Gives the loans that are overdue on that day, in the order lend shows them, without the day they began.
    calls: read_overdue(day)

checks:
  - sentence: <loan> <is> overdue on <day>
    means: The loan is among those that lend gives as overdue on that day.
    calls: check_overdue(loan, day, is)
```

In place of those with the same name:

```yaml
values:
  - name: row
    means: A loan as it is stored and shown. Without a due day it has no due_day.
    fields: {thing: thing, person: person, since: day, due_day: day}

kinds:
  - name: loan
    means: >-
      One thing that one person has, from a day until it ends, perhaps with a day when it is due. A thing or a person
      that isn't given gets a name of its own, and a first day that isn't given is 2026-11-01.
    fields: {thing: thing, person: person, since: day, due_day: day}
    calls: lend(thing, person, since, due_day)
```

## The functions behind them
In [tests/spec.rs](../../tests/spec.rs):
- `lend` fills in what isn't given. With a due day it fails with "not built yet".
- `try_to_lend_with_due_day`, `read_overdue` and `check_overdue` fail with "not built yet".

The Tasks that are blocked by this one make them ask `lend` instead.

## Done when
- [ ] The spec passes as before
- [ ] dialekt reads the scenarios of the other two Tasks, and each of them stops at "not built yet"
