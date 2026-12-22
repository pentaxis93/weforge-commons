# 43. A credit gate's status answer carries its estimate under one of three bases, as the capacity meter reads it

Date: 2026-12-21

## Status

Accepted

## Context

The change `gemini-api-credits` gives the city a metered route to the paid
Gemini API. Every call goes through a gate, a service that holds the API key,
books what each call costs in a ledger and refuses a call that would pass its
caps. Google answers no query for the balance that is left, so the ledger is
the only record of it. The gate is built in weforge-infra
(`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`).

The city's capacity meter shows that balance on the capacity card beside the
subscriptions that [ADR 0027](0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md)
makes a city's capacity, and the wake tells the Mayor when the balance runs
out, its spend spikes or its models drift. The meter is built in
weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). It must not hold or read
the key, since a reader that could would be a second route to the paid API,
outside the ledger. It asks the gate instead, with the gate's `status` request.

The answer to that request is therefore the one thing the two repositories
must agree on. weforge-method's ADR 0050
(`docs/adr/0050-a-credit-pool-is-a-provider-read-from-its-gate-s-socket-and-shown-as-a-row-of-its-own.md`)
decides the meter's side and leaves the record of the contract to this
repository, which holds the decisions that bind more than one WeForge
repository. The meter's side is built and in review; the gate's `status`
request is still being built. This record writes down the contract as the
meter reads it and as the change's approved design and plan have the gate give
it. It decides nothing that the gate and the meter do not already do.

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
`unreachable`; an exchange that does not finish in time, a gate whose queue of
connections stays full until then included, is a `timeout`.

### The answer

A status answer is one JSON object, `{"ok":true,"data":{...}}`. Any other
answer is a `shape` failure, including the gate's refusal envelope
(`{"ok":false,...}`, which it gives when it is too busy to serve the
connection) and a line that is not JSON.

The money fields are whole, non-negative numbers of micros: millionths of a
US dollar. `data` carries these fields:

| Field | Type | Unit | Present | Meaning |
| --- | --- | --- | --- | --- |
| `remaining_micros` | unsigned 64-bit integer | micros | always | The credit the ledger estimates is left, never below zero. |
| `burn_24h_micros` | unsigned 64-bit integer | micros | always | The spend the ledger has booked in the last 24 hours. |
| `burn_7d_micros` | unsigned 64-bit integer | micros | always | The spend the ledger has booked in the last seven days. |
| `daily_rate_micros` | unsigned 64-bit integer | micros a day | optional | The average daily spend over the last seven days, or since the anchor when that is shorter. Before 12 hours have passed since the anchor it is `0` when nothing has been spent, and absent otherwise. |
| `days_remaining_est` | unsigned 32-bit integer | whole days, rounded down | optional | How long the estimate lasts at the daily rate, less the monthly grants the gate assumes will arrive when it assumes any. Absent when there is no daily rate or the balance is not falling. |
| `anchored_at` | string, `YYYY-MM-DDTHH:MM:SSZ` | UTC | optional | When the operator last set the balance the estimate starts from. Absent when the gate has no anchor. |
| `basis` | string | none | always | What the estimate rests on: `ledger-est`, `unconfigured` or `exhausted-402`, as below. |
| `assumed_grants` | unsigned 32-bit integer | count | always | How many monthly grants the estimate assumes have arrived since the anchor; `0` when the operator has set the gate to assume none. |
| `burn_anomaly` | boolean | none | always | Whether the gate judges, by its own rule, that the pool's spend has spiked. |
| `model_drift` | array of strings | none | always, possibly empty | The gate's drift, sorted: `newer: <model id>` for a model Google lists that is a later version of a line the gate prices, and `gone: <model id>` for a priced model Google no longer lists. |

The meter fills the reading's time, provider, meter and gauge time itself, the
gauge time being the moment the gate answered. It takes an optional field that
is absent or `null` as absent. A present `anchored_at` must be a real UTC time
in the form above; the meter accepts a fractional part of a second, which it
drops, and takes any other string as a `shape` failure. The meter does not
check the form of the drift entries; it shows them as the gate gives them.

The always-present fields drive the card and the wake, so the meter takes an
answer that lacks one, or gives any field above a value of the wrong type, as a
`shape` failure, never as a reading with that field taken to be zero or clear.
It reads only the fields above and ignores any other field of `data`, which
the gate may carry for its own clients.

### The three bases

The `basis` is one of three values. An answer with any other value is a
`shape` failure, because the card and the wake would otherwise take it for an
ordinary balance.

- **`ledger-est`**: the gate has a key and an anchor and is not latched.
  `remaining_micros` is the estimate: the credit and prepay the operator
  anchored, plus the grants the gate assumes have arrived, less what the
  ledger has booked since the anchor. An estimate of `0` is still
  `ledger-est`; only the latch makes a pool exhausted. The meter shows the
  estimate left, the assumed grants, the daily rate, the runway when there is
  one and the anchor's date.
- **`unconfigured`**: the gate has no key, or no anchor to estimate from. The
  money fields are `0` and `anchored_at` is absent. The pool is waiting for the
  operator, so the meter shows it as unconfigured, and the wake tells the
  Mayor nothing from such a reading and, while it is current, does not count
  the pool as a stopped meter.
- **`exhausted-402`**: Google answered a call with HTTP 402, Payment Required,
  and the gate has latched: it refuses every call to generate until the
  operator clears the latch, while it still answers `status`.
  `remaining_micros` is `0`, and the other fields keep their meaning. A
  latched gate answers this basis with no key or no anchor as well, its money
  fields then `0` and `anchored_at` absent, so that a refusal already told
  does not read as cleared. The meter shows the pool as exhausted, with the
  anchor's date where there is one, and the wake tells the Mayor when the
  basis turns to `exhausted-402`.

### What the wake tells

The wake tells the Mayor of three conditions, each on its own: the basis
`exhausted-402`, `burn_anomaly` holding, and `model_drift` non-empty. It tells
each once when it turns on in a current `ledger-est` or `exhausted-402`
reading, and the card marks a spike under either basis. A drift list that
changes while it stays non-empty is not told again. A current reading of any
of the three bases that lacks a condition clears it, so that it is told again
when it next turns on, while a reading that is old or a failure neither tells
nor clears any, as weforge-method's ADR 0050 decides.

## Consequences

A change to the answer binds both repositories, so it is a change to this
record, proposed here with the gate's and the meter's changes, since not every
such change shows itself. Removing or renaming a required field, changing a
field's type, or adding a basis the gate then sends turns those readings into
`shape` failures until the meter follows, and the wake tells failures as a
stopped meter; the meter defaults no required field, so that those changes are
never quiet. Removing or renaming an optional field reads as its absence, and
changing a field's unit or meaning under the same type reads as an ordinary
value, so the meter would show a wrong figure and say nothing. A field the
meter does not read can be added to the answer without changing this record.

weforge-method's ADR 0050 is to cite this record from its Consequences, where it
now says the record is still to come. weforge-infra's gate is to answer
`status` as this record says, and a change to its answer cites this record.
