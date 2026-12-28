---
type: Task
kind: Change
story: story.md
blocked-by: 1-due-day.md
---
# `lend overdue` shows the loans that are late

**What it gives the Story:** the overdue loans, apart from all the others.

**Not ready to start:** the words of `lending v0` aren't defined yet.

## What must hold
Both rules are new in [the spec](../../lending.feature), and nothing in it changes.

```gherkin
Feature: overdue loans
  Uses:
    data v0
    lending v0

  Rule: A loan is overdue from the day after its due day until it ends

    Scenario: on the due day and the day after
      Given a loan with {due_day: 2026-11-08} -> $Drill
      Then $Drill isn't overdue on "2026-11-08"
      And $Drill is overdue on "2026-11-09"

    Scenario: a loan that has ended
      Given a loan with {due_day: 2026-11-08} -> $Drill
      Then $Drill is overdue on "2026-11-09"
      When $Drill ends
      Then $Drill isn't overdue on "2026-11-09"

    Scenario: no due day
      Given a loan with {since: 2026-11-06} -> $Tent
      Then $Tent isn't overdue on "2027-11-06"

  Rule: The overdue loans say who has what, and the most overdue comes first

    Scenario: two are late and one isn't
      Given a loan with {thing: drill, person: Anna, due_day: 2026-11-08}
      And a loan with {thing: tent, person: Vera, due_day: 2026-11-20}
      And a loan with {thing: step ladder, person: Omar, due_day: 2026-11-03}
      When the overdue loans on "2026-11-10" are read
      Then $result equals:
        | thing       | person | due_day    |
        |-------------|--------|------------|
        | step ladder | Omar   | 2026-11-03 |
        | drill       | Anna   | 2026-11-08 |

    Scenario: nothing is overdue
      Given a loan with {thing: drill, person: Anna, due_day: 2026-11-08}
      And a loan with {thing: tent, person: Vera}
      When the overdue loans on "2026-11-08" are read
      Then $result is empty
```

## On the command line
- `lend overdue` shows the loans that are overdue today, each as `drill: Anna, due 2026-11-08`. When there are none, it
  prints nothing and succeeds, as `lend list` does.

## What it assumes
- A command of its own rather than a mark in `lend list`: in the case, a late loan was missed among the others.
