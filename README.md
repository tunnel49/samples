# Samples

Small code bases, each with a Story and the Tasks it takes, to show what well-formed work looks like. The Tasks aren't
done: the code is as it was before the Story. The people and events in a Story are made up.

- [lend](lend/README.md): a command that remembers what you have lent to whom.
  Its [spec](lend/lending.feature) says what it does today. Its Story: [overdue loans](lend/stories/overdue-loans/story.md)

The spec, and what must hold in a Task, are written in [dialekt](https://github.com/tunnel49/dialekt), as scenarios that
are to run as the tests. In a Task, `+` adds a rule or a scenario to the spec, `~` replaces the one with the same name,
and `x` removes it. A Task doesn't say what it was, and what it doesn't mention stays as it is.

What a Story and a Task are: [loom's conventions](https://github.com/tunnel49/loom/blob/main/docs/conventions.md#issues).
