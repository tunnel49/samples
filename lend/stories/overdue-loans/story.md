---
type: Story
kind: Feature
---
# You can see which loans are overdue

As someone who lends out my things, I want to see which of them should have been back by now, in order to ask for them
before I need them myself.

## The case
A drill was lent to a neighbour on a Friday, for the weekend. Five weeks later its owner needed it to put up a shelf.
`lend list` said who had it and since when, but not that it should have been back long ago. The neighbour was away, so
the owner hired a drill for 300 kronor. The owner had looked at the list twice in those weeks, and nothing in it stood
out.

## Done when
- [ ] Someone who said when a thing should be back can see, from the day after, that it is overdue and who has it

## Tasks
1. [The spec can speak of due days and overdue loans](1-words.md)
2. [A loan can have a day when it is due](2-due-day.md)
3. [`lend overdue` shows the loans that are late](3-overdue.md)
