---
type: Task
kind: Change
story: story.md
---
# A loan can have a day when it is due

**What it gives the Story:** the day that decides whether a loan is overdue. Of use by itself too: the list then says
when each thing should be back.

**Not ready to start:** its new words, such as `due_day`, aren't in [lending.yaml](../../lending.yaml) yet.

## What must hold
```gherkin
Feature: lending
  Uses:
    data v0
    /lend/lending.yaml

  + Rule: A loan says when it is due, if a day was agreed

    + Scenario: a loan with a due day
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06, due_day: 2026-11-08}
      When the loans are read
      Then $result equals:
        | thing | person | since      | due_day    |
        |-------|--------|------------|------------|
        | drill | Anna   | 2026-11-06 | 2026-11-08 |

  + Rule: A due day is a day in the calendar, and not before the loan begins

    + Scenario: due the same day
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06, due_day: 2026-11-06}
      When the loans are read
      Then $result equals:
        | thing | person | since      | due_day    |
        |-------|--------|------------|------------|
        | drill | Anna   | 2026-11-06 | 2026-11-06 |

    + Scenario: due the day before
      Given a loan with {thing: tent, person: Vera, since: 2026-11-05}
      When we try to lend "drill" to "Anna" on "2026-11-06" until "2026-11-05" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "2026-11-05 is before the loan begins"
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | tent  | Vera   | 2026-11-05 |

    + Scenario: a day that doesn't exist
      Given a loan with {thing: tent, person: Vera, since: 2026-11-05}
      When we try to lend "drill" to "Anna" on "2026-11-06" until "2026-11-31" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "2026-11-31 is not a day in the calendar"
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | tent  | Vera   | 2026-11-05 |
```

## On the command line
- `lend out drill Anna 2026-11-08` lends the drill until that day. Without a day it works as it does now.
- `lend list` shows `drill: Anna, since 2026-11-06, due 2026-11-08`. A loan without a due day is shown as it is now.

## What it assumes
- A loan without a due day has no `due_day` at all, so every table in [the spec](../../lending.feature) still holds.
- The day is given when the thing is lent. The case needs no way to change it afterwards.
