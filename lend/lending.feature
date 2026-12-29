Feature: lending
  Uses:
    data v0
    /lend/lending.yaml

  Rule: A loan says who has what, and since when

    Scenario: two loans, in the order they were made
      Given a loan with {thing: step ladder, person: Omar, since: 2026-11-06}
      And a loan with {thing: drill, person: Anna, since: 2026-11-09}
      When the loans are read
      Then $result equals:
        | thing       | person | since      |
        |-------------|--------|------------|
        | step ladder | Omar   | 2026-11-06 |
        | drill       | Anna   | 2026-11-09 |

    Scenario: nothing is lent
      When the loans are read
      Then $result is empty

    Scenario: a loan without a thing
      When we try to lend "" to "Anna" on "2026-11-06" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $loans is empty

    Scenario: a loan without a person
      When we try to lend "drill" to "" on "2026-11-06" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $loans is empty

  Rule: A thing is lent to one person at a time

    Scenario: it is lent already
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06}
      When we try to lend "drill" to "Omar" on "2026-11-07" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "drill is already lent to Anna"
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Anna   | 2026-11-06 |

    Scenario: it has been given back
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06} -> $Drill
      When $Drill ends
      And we try to lend "drill" to "Omar" on "2026-11-09" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals false
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Omar   | 2026-11-09 |

  Rule: Giving a thing back ends its loan, and no other

    Scenario: one of two things
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06}
      And a loan with {thing: tent, person: Anna, since: 2026-11-06}
      When we try to give back "drill" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals false
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | tent  | Anna   | 2026-11-06 |

    Scenario: a thing that isn't lent
      Given a loan with {thing: drill, person: Anna, since: 2026-11-06}
      When we try to give back "saw" -> $answer
      And the loans are read -> $loans
      Then $answer.refused equals true
      And $answer.reason equals "saw is not lent to anyone"
      And $loans equals:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Anna   | 2026-11-06 |

  Rule: Stored loans are kept

    Scenario: a new loan beside a stored one
      Given the stored loans are:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Anna   | 2026-11-06 |
      And a loan with {thing: tent, person: Vera, since: 2026-11-09}
      When the loans are read
      Then $result equals:
        | thing | person | since      |
        |-------|--------|------------|
        | drill | Anna   | 2026-11-06 |
        | tent  | Vera   | 2026-11-09 |
