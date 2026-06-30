# Claude Code Instructions

These standards mirror `/Users/kevinz/gm/algo-trading/.codex/AGENTS.md` — the same discipline applies regardless of which agent is making the change.

## New Signals

- When adding a new signal, add a capture test with reasonable sampling that
  exercises interesting points in time. Prefer `TradeSampler` when trade-time
  behavior matters, or `EOPSignalSampler` around the new signal when
  end-of-packet behavior matters. An `Expression` such as `signal > X` can be a
  useful way to sample only meaningful changes.
- The capture test should always also capture enough context to understand the
  market state: best bid price, best bid quantity, best ask quantity, best ask
  price (`BP`, `BQ`, `AQ`, `AP`), `TradeAttrImpulse(signed_quantity)`, and
  `TradeAttrImpulse(price)`.
- The fixture should contain at least 200 rows so there is enough data to reason
  about the signal behavior.

## Signal And Feed Parser Changes

- Before modifying a signal or feed parser, check whether the repo already has
  sufficient capture tests that show the current behavior.
- If coverage is not sufficient, add the missing capture tests and commit them
  in an earlier commit before changing the signal or parser.
- After making the signal or parser change, inspect the capture test diffs and
  ensure the behavior change is reflected in a way that makes sense.

## Capture Test Diffs

- When changing or regenerating capture tests, review the fixture and snapshot
  diffs from the perspective of an independent reviewer.
- Confirm that every changed row, column, timestamp, and value is explained by
  the intended code or spec change.
- Treat unrelated fixture churn, suspicious missing rows, unexpected extra rows,
  or unexplained value changes as blockers to committing until they are
  understood and called out.

## Test Placement

- New tests live in `crates/<name>/tests/<feature>.rs` (integration tests) by
  default. They exercise only the crate's public API. If the crate doesn't
  already have a `tests/` directory, create one.
- Tests that need access to private items, `pub(crate)` internals, or test-only
  fixtures that should NOT be exposed in the public API may remain inline
  (`#[cfg(test)] mod tests`). When choosing inline, add a one-line comment
  above the `#[cfg(test)]` attribute explaining what the inline test reaches
  that an integration test couldn't.
- Test-only fixtures (`FakeKuruClient`-style mocks, `ProbeActor`-style probes)
  belong inside the inline `#[cfg(test)] mod tests` block they're used in.
  Do NOT make them `pub` solely to satisfy a `tests/` placement.
- When an integration test file needs a sibling crate's items (e.g. types from
  `algo-mm-core` while testing `algo-mm-execution`), add the sibling as a
  `[dev-dependencies]` entry in the crate's `Cargo.toml`; don't widen
  re-exports just for tests.
