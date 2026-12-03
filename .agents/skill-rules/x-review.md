# TTstack review

Map the change to its subsystem in the [review guide](../../docs/ai/review-core.md).
For guest lifecycle, placement, networking or state transitions, trace the
[lifecycle invariants](../../docs/ai/lifecycle-patterns.md) and check candidate
findings against the [false-positive guide](../../docs/ai/false-positive-guide.md).

For a public API, persisted state or changed default, check the
[REST contract](../../docs/rest-api.md) and [compatibility guide](../../docs/compatibility.md).
For proposed redesigns, use the [pragmatic engineering guide](../../docs/ai/pragmatic-engineering.md)
to assess the operator-visible problem and the cost of the change.
