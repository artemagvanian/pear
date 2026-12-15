# 0. Installation

## Prerequisites

- [rustup]. The toolchain itself is installed automatically from [`rust-toolchain.toml`]
  (`nightly-2024-01-06` plus the `rust-src` and `rustc-dev` components).

## Install

From the repository root:

```sh
make fetch-deps install
```

| Target | What it does |
|---|---|
| `fetch-deps` | `git submodule update --init --recursive` (forks of [`rustc_plugin`] and [Flowistry]) |
| `install` | `cargo install --locked --path pear_frontend` |

This puts two binaries in `~/.cargo/bin` (sources in [`pear_frontend/src/bin/`]):

| Binary | Role |
|---|---|
| `cargo-pear` | cargo subcommand; re-invokes cargo with the driver as the compiler |
| `pear-driver` | replaces `rustc` for each crate and runs the analysis |

The same step installs the Scrutinizer counterparts, used in [chapter 4](4-scrutinizer.md).
Plain `make` also runs the test suites, which takes much longer. See the [`Makefile`].

## Run

```sh
cd tutorial/2-plain-pear/simple_crate
cargo clean && cargo pear
```

- Mark each entry point with `#[pear::analysis_entry]`. Use `cargo pear --filter <regex>` to select among them.
- After `cargo clean`, PEAR first compiles the standard library, which takes about 10 seconds
  (see [1. Background](1-background.md#flags-pear-passes)).
- Run `cargo clean` first. Cargo skips crates that are up to date, and a skipped crate is not analyzed.
- The crate must build with the pinned toolchain. Crates under this repository pick it up from
  `rust-toolchain.toml`; elsewhere use `cargo +nightly-2024-01-06 pear`.

## Output

Results are written to the directory you ran from; [2.1](2-1-single-crate.md) describes them. PEAR
also leaves an `output.pear.log`, normally empty, in the directory of every crate it compiles[^logs].

## Drawing graphs (optional)

[`tutorial/tools/pear2dot.py`] turns PEAR's JSON output into a picture. The walkthrough chapters
use it. It needs Python 3.6 or later and [Graphviz] for the `dot` command (`brew install graphviz`
on macOS, `sudo apt install graphviz` on Debian or Ubuntu). It uses only Python's standard
library, so no virtual environment is needed.

The script is not part of PEAR. It was written for this tutorial by Claude Fable.

## Run the test suite

```sh
make test-pear   # cargo pear on tests/
```

[^logs]: That includes path dependencies, and the standard library sources inside the rustup
    toolchain.

<!-- PEAR links are pinned to commit 9fb9325. -->
[rustup]: https://rust-lang.github.io/rustup/installation/index.html
[`rustc_plugin`]: https://github.com/cognitive-engineering-lab/rustc_plugin
[Flowistry]: https://github.com/willcrichton/flowistry
[`rust-toolchain.toml`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/rust-toolchain.toml
[`Makefile`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/Makefile
[`pear_frontend/src/bin/`]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/bin
[Graphviz]: https://graphviz.org/download/

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/tools/pear2dot.py`]: https://github.com/artemagvanian/pear/blob/main/tutorial/tools/pear2dot.py
