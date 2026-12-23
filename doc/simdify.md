# Purpose

This document tracks how I intend to SIMD-ify various scalar parsing

In short order:

- Plain scalars
- Single-quote
- Double-quote
- Folded/Literal blocks
- Numbers?

## Plain scalar

To simdify plain scalar I need to break down plain scalar into two parts:

1. Finding text part
2. Whitespace skipping

### Finding text part

To find text part we need to check scalar for not being
WS(` `, `\t`) or BR (`\n`, `\r`) followed by structurals
due to ambiguity with various YAML structures.

This in scanner is already pre-dealt when you start `scan_plain_scalar`.
To find end of plain scalar scan for:

- EOL (`\r` `\n`)
- EOF
- Start of map/list like `: `, ` #`
- Inside flow structures, it can't have any of (`,` `{` `}` `[` `]`).

**Solution**: Use the classifier trick to quickly find EOL, or start of block/flow structural.
Once that is done, switch to whitespace skipping, and back and forth, until we reach structural or invalid symbol
like `---`/`...`








