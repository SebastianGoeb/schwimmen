# Scoring

For developers. A score is a time in seconds, lower is better: the swimming time plus 5 minutes for every violated rule.

It is implemented twice, and both implementations are tested with the same tables:

| | Code | Test |
|---|---|---|
| TypeScript, used by the app | `web/src/lib/schwimmen/search/score/` | `cd web && npm test` |
| Rust, not used by the app yet | `rust/src/score/` | `cd rust && cargo test` |

Only scoring exists in Rust. The search itself (random start, mutations, simulated annealing) is TypeScript only.

## Test tables

`relay.test.csv`, `team.test.csv` and `state.test.csv` are next to the TypeScript code. One row is one case:

```
description                  | genders | disciplineToSwimmerToTime | swimmerIndices | expectedScore | expectedErrors
violation: min one male      | [1, 1]  | [[10, 20], [30, 40]]      | [0, 1]         | 330           | ["min-one-male"]
```

- Columns are separated by `|`. The description is plain text, every other cell is JSON.
- Gender `0` is male, `1` is female. Swimmers, disciplines and relays are numbered from 0.
- `disciplineToSwimmerToTime` has a row per discipline with a time per swimmer.
- `swimmerIndices` lists the swimmer of each leg, grouped by relay (team table) and by team (state table).

A new row runs in both languages without touching test code. A new column has to be read in both: `*.test.ts` and
`rust/tests/score_tables.rs`.
