# 43. A credit gate's status answer carries its estimate under one of three bases, as the capacity meter reads it

Date: 2026-12-21

## Status

Accepted

Amended 2026-12-27 to carry confirmed promotional credit and its next expiry
alongside the three fields the 2026-12-23 revision established.

## Context

The change `gemini-api-credits` gives the city a metered route to the paid
Gemini API. Every call goes through a gate, a service that holds the API key,
books what each call costs in a ledger and refuses a call that would pass its
caps. Google answers no query for the balance that is left, so the ledger is
what the city can pace its spending by. The gate is built in weforge-infra
(`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`).

The city's capacity meter shows that pace on the capacity card beside the
subscriptions that [ADR 0027](0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md)
makes a city's capacity, and the wake tells the Mayor when Google
asks for payment. The meter is built in
weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). It must not hold or read
the key, since a reader that could would be a second route to the paid API,
outside the ledger. It asks the gate instead, with the gate's `status` request.

The answer to that request is therefore the one thing the two repositories
must agree on. weforge-method's ADR 0050
(`docs/adr/0050-a-credit-pool-is-a-provider-read-from-its-gate-s-socket-and-shown-as-a-row-of-its-own.md`)
decides the meter's side and leaves the record of the contract to this
repository, which holds the decisions that bind more than one WeForge
repository.

## Decision

### The exchange

The gate listens on a Unix stream socket, which the city's capacity table
names for the pool. The meter connects, writes the single line
`{"op":"status"}` followed by a newline, and reads one line back, which the
gate ends with a newline before it closes the connection. The gate answers
from its ledger and its own state alone, without calling Google or reading
its key, so a reading costs nothing.

The meter allows the whole exchange, connecting, writing and reading, two
seconds, or less when the card has less time left. It reads up to the first
newline or until the gate closes the connection, and stops reading once it
holds 64 KiB, so the answer line must be shorter than that. A socket that is
absent or refuses the connection, or any other error of the socket, is
`unreachable`; an answer that does not come in time is a `timeout`.

### The answer

A status answer is one JSON object, `{"ok":true,"data":{...}}`. Any other
answer is a `shape` failure, including the gate's `{"ok":false,...}` and a line
that is not JSON.

The money fields are whole, non-negative numbers of micros: millionths of a
US dollar. `data` carries these fields:

| Field | Type | Unit | Present | Meaning |
| --- | --- | --- | --- | --- |
| `remaining_micros` | unsigned 64-bit integer | micros | always | What is left of a month's credit: the monthly credit less the spend the ledger has booked in the last 30 days, never below zero. |
| `burn_24h_micros` | unsigned 64-bit integer | micros | always | The spend the ledger has booked in the last 24 hours. |
| `basis` | string | none | always | What the figures rest on: `ledger-est`, `unconfigured` or `exhausted-402`, as below. |
| `verified_credit` | object | none | optional | The confirmed promotional grants still spendable and the next drop in that estimate. |

`remaining_micros` is a pace and not the balance, which only Google knows:
credit left from earlier months and prepaid money are not in it.

When `verified_credit` is present, its `remaining_micros` is the conservative
estimate of the spendable promotional balance. It counts only confirmed grants
that have yet to reach their cutoff, less all spend booked since the reading
that established those grants. It includes unfinished reservations in that
deduction. The optional or null `next_expiry` contains an `at` in UTC Unix
seconds and `micros` in millionths of a US dollar. That amount is the drop in
the estimated balance at the next cutoff if no more calls are made. It does
not assert how much Google has used from any individual grant. No next expiry
is reported when the estimate is zero.

The meter fills the reading's time, provider, meter and gauge time itself, the
gauge time being the moment the gate answered. It takes an answer that lacks a
required field, or gives a recognized field a value of the wrong type, as a
`shape` failure. It ignores unknown fields. The card prefers the verified
estimate when present. An older meter or card can continue using the old pace,
whose meaning stays the same, and a newer card can read older gates and
recorded readings that carry only the pace.

### The three bases

The `basis` is one of three values. An answer with any other value is a
`shape` failure, because the card and the wake would otherwise take it for an
ordinary balance.

- **`ledger-est`**: the gate has a key and is not latched. The meter shows the
  verified estimate or legacy pace and the last day's spend. Zero verified
  credit can stop admission while the basis stays `ledger-est`. The exhausted
  status is reserved for the payment latch.
- **`unconfigured`**: the gate has no key. The pool is waiting for the operator,
  so the meter shows it as unconfigured, and the wake tells the Mayor nothing
  from such a reading and, while it is current, does not count the pool as a
  stopped meter.
- **`exhausted-402`**: Google answered a call with HTTP 402, Payment Required,
  and the gate has latched: it refuses every call to generate until the
  operator lifts the latch, while it still answers `status`. A latched gate
  answers this basis with no key as well, so that a latch already told does not
  read as cleared. The meter shows the pool as exhausted.

### What the wake tells

The wake tells the Mayor once when the basis turns to `exhausted-402`. A current
reading of another basis clears it, so that it is told again when it next turns
on, while a reading that is old or a failure neither tells nor clears it, as
weforge-method's ADR 0050 decides.

## Consequences

A change to the answer binds both repositories, so it is a change to this
record, proposed here with the gate's and the meter's changes, since not every
such change shows itself. Removing or renaming a field, changing its type, or
adding a basis the gate then sends turns those readings into `shape` failures
until the meter follows, and the wake tells failures as a stopped meter.
Changing a field's unit or meaning under the same type reads as an ordinary
value, so the meter would show a wrong figure and say nothing. A field the
meter does not read can be added to the answer without changing this record.

weforge-method's ADR 0050 cites this record, and weforge-infra's gate answers
`status` as it says.
