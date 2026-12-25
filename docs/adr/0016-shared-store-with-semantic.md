# ADR-0016: Share a directory with relate-semantic

Status: Accepted

Amends [ADR-0004](0004-plan-graph-schema.md).

## Context

Relate Flow tells an agent the next step. Relate Semantic keeps the facts that step needs. ADR-0004 refused a store that had nodes and no `:Plan`, so a directory of claims could not also hold a plan.

## Decision

One directory may hold both graphs. The guard allows six labels: `Plan`, `Step`, `Attempt`, `Memory`, `Scope`, and `Subject`. Any other label is `foreign_store`. Relate Flow still writes only `Plan`, `Step`, and `Attempt`, and it does not read a claim. A directory of claims and no plan opens, and `show` returns `no_plan`.

`SUPERSEDES` is used by both graphs, on different node pairs. Relate Flow creates no uniqueness constraints.

A scratch pad, or any later tool, is not in this set.

One process holds the writer lock. The other gets `store_busy`.

## Alternatives considered

- Delete the guard. A directory from an unrelated tool would then be writable.
- Keep separate directories.

## Consequences

Point `relate-flow` and `relate-semantic` at the same path. `docs/storage.md` lists the labels the directory may hold. ADR-0004's sentence that a store with nodes and no `:Plan` is `foreign_store` no longer holds.
