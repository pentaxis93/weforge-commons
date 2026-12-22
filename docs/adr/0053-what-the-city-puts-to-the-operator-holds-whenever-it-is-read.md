# 53. What the city puts to the operator holds whenever it is read

Date: 2026-12-22

## Status

Accepted

Amends
[ADR 0016](0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md):
the form of a proposal is extended, and a bare veto holds from the moment it
is given.

## Context

A city reaches its operator in a few ways: a proposal, an item in the
liaison's conversation, an act for their hand, a session made ready for them.
When the city writes one of these, no session can know what hour it will be
for the operator when they read it, where they will be or what they will have
to hand, what they will be in the middle of, how soon they will answer, or what
they will remember of an earlier item. A text built on a guess at any of these
is wrong whenever the guess is, and a guess drawn from old messages drifts. In
the 16 days to 2026-12-22, 16 of the city's 39 proposals used a word such as
"today" or "tonight", which is wrong on any other day, 21 asked for something
to be sent back, and all 39 told the operator to answer from a terminal.

This record renders what the operator has decided:

- 2026-11-28: only a real dependency stops work, and every wait names
  something that can be checked.
- 2026-11-29 and 2026-11-30: an act for their hand on their devices comes as
  one run, a file on the city's host that they fetch and run with one short
  line. It stops at its first failure, checks itself, and ends by printing the
  lines to send back. One run replaces several pasted blocks, and a long
  pasted block has lost characters. This record keeps that reason, the cost of
  pasting, and so prints the lines only where the city cannot read the result.
- 2026-12-18: the queue is the buffer between the city's clock and theirs.
  What needs them is made ready, whole, and queued, and they take it from the
  queue. Nothing asks them for a window or a time, and nothing is planned
  around when they will be free.
- 2026-12-19: a question in a design that only they can answer waits with no
  deadline.
- 2026-12-21: what the city builds for them serves a phone first.
- 2026-12-22: the city does not track their time zone or their waking hours,
  and a workflow that seems to need either is redesigned. Nothing asked of
  them needs an answer sooner than 24 hours. What is tied to a time is asked
  at least that far ahead, or arranged so that a late answer degrades the work
  and does not stop it. An alert goes out when it is ready.
- 2026-12-22: the city may tidy a small thing of theirs that stands in its
  work, within the limits the Decision gives. They decided it after the design
  below was written, so it settles the question the design leaves waiting.

The design that renders them is in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), at
`docs/superpowers/specs/2026-12-22-operator-state-design.md`. The liaison
approved it on 2026-12-22 in the operator's part. How a word is answered, and
that a bare no holds, are the liaison's own answers there, for the operator to
correct.

The courses declined: writing each item around when the operator seems to be
free, which no session can read; and suspending related work while an act
waits for them, which would park the city on a date nobody knows.

## Decision

Whatever the city puts to the operator is just as right if they read it, or
act on it, now, in an hour, tomorrow, or in a week, at any hour and from any
device. Where lateness changes something, the item says what changes and gives
the date, in UTC.

Of the operator's own state the city uses only events and records: a message
from them, from which nothing lasting follows; a decision of theirs, read from
its record when it is used; a dated statement of theirs that some act cannot
be done for a time, of which the city records only what it does differently
and until when, and which lapses by its own date; and their device's settings,
which decide what sounds. A recorded schedule is the city's: it says when the
city has a thing ready, and never where the person is.

What needs the operator is made ready, whole, and queued as soon as it can be.
Nothing is held back for a better moment, and nothing is sent to ask about
their state.

### Four kinds, told apart by what silence does

| Kind | What it is | What silence does |
| --- | --- | --- |
| An account | The city decided or acted within its work, and says what it did and how to put it back | Nothing waits on it |
| A word | A decision that is the operator's | It passes the default at the deadline, where the city's setting lets silence pass a proposal and no decision of theirs says this kind never passes; otherwise it waits |
| A hand | An act no session of the city can do | It never passes |
| A sitting | Their time in a session | It never passes; the session stays ready |

The setting is the one
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
gives the city's owner. Which kind a matter is follows from these tests, taken
in order. The first that fits decides.

1. **A decision on record settles it.** The liaison or the Mayor answers from
   the record and cites it, and nothing is put to the operator.
2. **It is the operator's**, as
   [ADR 0051](0051-a-question-of-the-mayor-s-is-answered-by-whoever-can-see-its-truth-best.md)
   lists what comes to them: a real trade-off of values, what the project is,
   their money, a public commitment in their name, an answer that would change
   what they asked for, or a question whose answer needs a fact only they
   hold. It is a word, however easily it could be put back.
3. **No session can do it.** It is an act only their hand can do. Before it is
   put to them, the Mayor has seen why no session can, and the item says so.
   It is put in the cheapest form that serves its purpose, and it is never a
   gate they did not ask for, as ADR 0051 has it.
4. **A session can see the truth of it.** It turns on what the system does,
   what each option costs, and what can be undone. The liaison or the Mayor
   answers by its own judgment, surer the costlier a wrong answer is to undo,
   records the answer as its own with its reason, and gives an account.
5. **It is the city's own act, inside its work and on its own things, and the
   city can put it back with nothing lost meanwhile.** It is done, recorded
   with how to put it back, and told as an account.

Whether the operator has finished with a thing of their own is a fact only
they hold, and one rule of theirs settles when the city need not ask for it.
The city may tidy a small thing of the operator's own that stands in its work,
without asking, when it can see that nothing of theirs still uses the thing
and has first kept a complete copy at a named place, and it tells them
afterwards in an account with the way back; otherwise it asks in one line and
leaves the thing as it is until they say yes, which silence never does for
them, and nothing else waits. Before it removes commits that have not merged,
it records the removal on a bead, as
[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md) asks. The reason
is that being asked each time costs the operator more attention than a rare
mistake would. The cost taken is that the city may sometimes remove a thing
they still wanted, which they then ask to have restored. The rule is the
operator's for their own city, and no default of a released factory.

The city's work has a boundary. The operator's accounts, machines, private
notes, and other projects are outside it, and neither the fifth test nor the
rule on their own things reaches them. What has been published or sent cannot
be put back, so neither covers it.

Accounts are given together, as one short list in the liaison's first reply
after the operator writes, one line each: what was done, the date, and how to
put it back. An account asks nothing, does not ring, and does not enter the
queue. A sitting is made ready and queued for the operator to start, and the
city never calls for one.

### The item is whole

A proposal, or an item of the liaison's own, stands by itself for a reader who
has forgotten the last one. Its first screen, at a phone's width, holds:

- the ask, in one line;
- what it needs of them, a word or their hand, with the device or the place a
  hand takes, and about how many minutes;
- why it is theirs;
- what stands still until it is done, and what goes on regardless;
- where the world's clock bears on it, the date it lapses and what is lost
  then;
- what silence does.

The body of a word gives the options, the proposed one first, each with its
trade-off, and why the first is the default. The body of a hand gives the act,
what it does, what it interrupts and for how long, what it refuses by itself,
and what to do if it stops. Either says where the change stands, with dates.

An item holds no relative day or part of a day, no time set by the city's
convenience, no word about the operator's state, no reference to what they are
assumed to remember, and no request for a time or a window.

### The answer

A word takes a few words to answer, which a phone is enough for: yes, an
option's number, no, or later. They go to the liaison, and to the Mayor where
no liaison runs. An answer the operator gives the Mayor counts the same, as on
a proposal that reached them directly. A number approves only what the text it
answers says, so the option's text, and not its number, is written on the
proposal's bead. An answer in other words is as good as a number. Later asks
for more time.

A bare no is a veto, and it holds from the moment it is given. Its reason is
asked for separately, and the veto does not wait for it.

How a session is reached, and the store's own way in when neither answers, is
written once in the factory's reference and the city's instructions, and not
in each item.

### Two dates

A deadline is ADR 0016's: the time at which silence passes a proposal. A lapse
is the world's: after it the act or the answer is worth nothing. They are two
facts, and neither stands for the other. An item may carry both, one, or
neither, and where it carries both, the deadline is no later than the lapse.
From the lapse on silence passes nothing, even where the deadline falls at the
same time: the city closes the item, saying what was lost, or replaces it.

Nothing asked of the operator needs an answer sooner than 24 hours. A proposal
or item published for them gives at least 24 hours of notice before it lapses,
or says what degrades when it lapses, the work being arranged so that a late
answer degrades it and does not stop it. The notice counts from when the item
reaches them, and silence passes nothing that has not reached them.

ADR 0016's three doors, its window of 72 hours and floor of 24, and its
reminders stand, as do the silence setting of ADR 0031 and the route of
[ADR 0028](0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md).

### An act for their hand

Sessions in several repositories write these acts, so the rules are written
here once. Every act follows these:

- **It is valid whenever it is run.** It carries no window. An act that would
  be wrong a day later is not ready.
- **The city's own reading closes it.** Nothing is carried back that the city
  can read, from a machine, a session's start, or the service the act touched.
  Where only the operator can read a result, as after a manual step that leaves
  no mark the city can see, or with a credential only they can read, the item
  states exactly what to send back and why.
- **What follows waits on that reading or return**, never on a time at which
  the operator is expected to have acted.
- **One version is live.** When a newer act replaces an older one, the Mayor
  closes the older item in the same turn, with the reason and its replacement.
- **It holds only its real dependency.** While it waits in the queue, the city
  runs as if it were not there: no order and no other work is suspended for it.
  What it must not cross is settled when it starts. Where that cannot be done,
  the item says what stands still because of it.

An act that is a script follows these too:

- **It is one run.** It stops at its first failure and checks itself, and it
  prints lines to send back only where the city cannot read the result.
- **It checks its preconditions when it starts**, such as that the commit it
  was tested at is still the one to deploy, that no newer act has replaced it,
  that no work holds a lock it must not cross, and that it is clear of the
  city's scheduled work. Where one fails, it changes nothing and says, in the
  city's terms, when it can be run again.
- **It gives its own notice.** It prints what it will interrupt, read at that
  moment, and changes nothing until its notice has run. Stopping it before
  then leaves everything as it was. It asks for no confirmation: running it
  was their yes.
- **A stop says where it stands**: the stage, the fact that failed or could not
  be read, what changed if anything, and what can be done from the current
  state.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) links the form of an item and the
rules for an act from its loop.

The liaison's and the Mayor's instructions and the Mayor's channel follow this
record by changes of their own in weforge-method. An act written after this
record follows it, and the charge to write one names it.

An item may wait any length of time. The cost the city takes on is arranging
its work so that only what truly needs an item stands still while it waits.
