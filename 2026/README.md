# Advent of Code 2026 (Rust)

```sh
mise install            # installs the Rust toolchain
mise run new 3          # create src/bin/day03.rs from the template + fetch input
mise run run 3          # run day 3 (release)
mise run test 3         # run day 3's example tests (omit the day to test everything)
```

Inputs go in `inputs/dayNN.txt` (gitignored). To download them automatically, put your
adventofcode.com `session` cookie in `.env` (gitignored):

```
AOC_SESSION=...
```

Shared helpers live in `src/lib.rs`.
