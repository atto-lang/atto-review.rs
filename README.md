# Consolidate source-linked review evidence

Deduplicate findings by path, line and rule. Retain the highest severity and use the lexically first message to break exact-severity ties.

## Input

Supply whitespace-delimited `error|warning|note PATH LINE RULE MESSAGE...` records. Source line numbers start at 1.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
note src/main.atto:2 naming Rename helper
error src/main.atto:7 effect Blocking I/O
```

Run the tests with `cargo test --locked`.

## Current scope

This tool consolidates provided diagnostics. Review automation, semantic diffs and GitHub publication are future work.

## Input limits

Standard input is limited to 1 MiB.
