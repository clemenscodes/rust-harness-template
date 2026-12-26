# Roadmap

## Goal

What Harbor is, for whom, and what it has to be when it is finished, in a few sentences.

## Requirements

What the finished product does, grouped by concern. Every requirement is stated as it applies to the
finished product, never for a milestone.

## Approach

Which families of crates the product is built from, and in which order they come.

## Decided by the owner

Every decision of the owner that no other document in `docs` contains, each with its date:

- (owner, 2026-11-17) The product ships for `x86_64-unknown-linux-gnu` alone.
- (owner, 2026-11-17) No module admits `unsafe`.
- (owner, 2026-11-23) The gate `word` checks everything without exception: tests, strings, comments,
  documents and commit messages. Words that are always wrong in a technical domain are banned
  everywhere, in every text and every name, and `words.toml` of `rust-harness-gates` lists every form
  of them. `of`, `at` and `one` are banned in code alone, because they can be correct in
  technical prose.

- (owner, 2026-12-26) The gates live in a repository of their own, `rust-harness-gates`, as data and a
  program that reads it, and every project links them through Cargo. No project contains a copy.
- (owner, 2026-12-26) The books of terms are printed, never a source.
- (owner, 2026-12-26) The building blocks of domain driven design live in a repository of their own,
  `ddd`, and every project links them.
- (owner, 2026-12-26) The directories `products` and `stack` do not exist. Every family lives directly
  under `crates`, so no path and no import starts with either word.

## Open

The questions only the owner can answer, each with the options and a recommendation.
