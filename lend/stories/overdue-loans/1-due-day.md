---
type: Task
kind: Change
story: story.md
---
# A loan can have a day when it is due

**What it gives the Story:** the day that decides whether a loan is overdue. Of use by itself too: the list then says
when each thing should be back.

**Not ready to start:** the words of `lending v0` aren't defined yet.

## What must hold
```gherkin
Feature: due days
  Uses:
    data v0
    lending v0

  Rule: A loan keeps the due day it was made with, and needs none

    Scenario: one loan with a due day and one without
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06, due_day: 2026-11-08}
      And a loan with {thing: tent, person: Vera, since: 2026-11-07}
      When the loans are read
      Then $result equals:
        | thing | person | since      | due_day    |
        |-------|--------|------------|------------|
        | drill | Anna   | 2026-11-06 | 2026-11-08 |
        | tent  | Vera   | 2026-11-07 |            |

  Rule: A due day is a day in the calendar, and not before the loan begins

    Scenario: due the same day
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06, due_day: 2026-11-06}
      When the loans are read
      Then $result equals:
        | thing | person | since      | due_day    |
        |-------|--------|------------|------------|
        | drill | Anna   | 2026-11-06 | 2026-11-06 |

    Scenario: due the day before
      Given a loan with {thing: tent, person: Vera, since: 2026-11-05}
      When we try to lend "drill" to "Anna" on "2026-11-06" until "2026-11-05" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "2026-11-05 is before the loan begins"
      And $loans equals:
        | thing | person | since      | due_day |
        |-------|--------|------------|---------|
        | tent  | Vera   | 2026-11-05 |         |

    Scenario: a day that doesn't exist
      Given a loan with {thing: tent, person: Vera, since: 2026-11-05}
      When we try to lend "drill" to "Anna" on "2026-11-06" until "2026-11-31" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "2026-11-31 is not a day in the calendar"
      And $loans equals:
        | thing | person | since      | due_day |
        |-------|--------|------------|---------|
        | tent  | Vera   | 2026-11-05 |         |

  Rule: Loans stored without a due day are kept

    Scenario: a stored loan with no due day
      Given the stored loans are:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Anna   | 2026-11-06 |
      When the loans are read
      Then $result equals:
        | thing | person | since      | due_day |
        |-------|--------|------------|---------|
        | drill | Anna   | 2026-11-06 |         |
```

## On the command line
- `lend out drill Anna 2026-11-08` lends the drill until that day. Without a day it works as it does now.
- `lend list` shows `drill: Anna, since 2026-11-06, due 2026-11-08`. A loan without a due day is shown as it is now.

## What it assumes
- The day is given when the thing is lent. The case needs no way to change it afterwards.
