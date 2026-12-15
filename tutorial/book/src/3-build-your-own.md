# 3. Build your own analysis

An analysis is a small crate that uses PEAR as a library. This chapter builds one, `print_counter`.
It counts the places from which a function named `my_print` is called, in code that `main` can reach.

It is a query on the call graph and nothing more: it has no local half, and it never looks inside a
function body. Everything is in [`tutorial/3-build-your-own/`]:

| Directory | Content |
|---|---|
| `print_counter/` | [the analysis](#the-analysis) (33 lines) and [its setup](#the-setup) (55 lines, plus two 3-line binaries) |
| `single_crate/` | test: one crate |
| `multi_crate/` | test: two crates and an indirect call |

## The analysis

`src/analysis.rs` is the part that is specific to this analysis. `count_prints` takes a `TyCtxt`,
the handle to everything the compiler knows about the program. Every variable carries its type, to
show what PEAR and the compiler hand back; none of the annotations is required.

```rust
{{#include ../../3-build-your-own/print_counter/src/analysis.rs}}
```

| Line | What it does |
|---|---|
| `tcx.entry_fn(())` | finds the crate's `main`. A `DefId` is the compiler's id for a definition. |
| `Instance::mono` | turns it into an [instance](1-background.md#the-mir-stages-that-matter); `main` has no type arguments |
| [`collect_from`] | pass 1: everything `main` can reach ([2.2](2-2-indirect-call.md#two-passes)). A `Node` is one reached item and how it is used. The second result is the usage graph, not needed here. |
| [`refine_from`] | pass 2: the refined call graph, the one `cargo pear` writes to `main.refined.pear.json` |
| `graph.instances()` | every function in the graph |
| `graph.get_forward_edges(&caller)` | the calls that function makes, one `RefinedNode` per call |
| `call.instances()` | what one call may invoke: one function for a direct call, several for an indirect one |
| `tcx.opt_item_name(..)` | the callee's name, without its crate or module |
| `call.span()` | where the call is in the source |

The three graph methods are all of PEAR's graph API that this analysis needs
([source][graph-api])[^backward]. To a first approximation, the analysis counts call sites, not
executions[^edges].

## The setup

The rest gets the compiler to call `count_prints`. It would be the same for any analysis with no
local half.

`Cargo.toml`. [`pear_backend`] builds the call graph. [`rustc_plugin`] turns a crate into a cargo
subcommand that runs inside the compiler. Outside this repository, an analysis also needs PEAR's
`rust-toolchain.toml` and the same `rustc_plugin` fork.

```toml
{{#include ../../3-build-your-own/print_counter/Cargo.toml}}
```

`src/lib.rs`. `rustc_private` and the `extern crate` lines link the compiler's own crates, which
ship with the toolchain (`rustc-dev`) and are not on crates.io.

```rust
{{#include ../../3-build-your-own/print_counter/src/lib.rs}}
```

`src/bin/cargo-print-counter.rs` and `src/bin/print-counter-driver.rs`:

```rust
{{#include ../../3-build-your-own/print_counter/src/bin/cargo-print-counter.rs}}
```

```rust
{{#include ../../3-build-your-own/print_counter/src/bin/print-counter-driver.rs}}
```

In the order things run:

### 1. The two binaries

| Binary | Calls | Role |
|---|---|---|
| `cargo-print-counter` | [`cli_main`] | what `cargo print-counter` starts. It re-runs cargo with the driver in place of `rustc`. |
| `print-counter-driver` | [`driver_main`] | runs once per crate, and calls `PrintCounter::run`. |

### 2. `PrintCounter`, the plugin

It implements [`RustcPlugin`]. The lines that matter:

- **`driver_name`** must be the file name of the driver binary.
- **`CrateFilter::AllCrates`** sends every crate through the driver, dependencies and the standard
  library included. The flags below have to reach all of them.
- **`modify_cargo`** and **`modify_compiler_args`** add PEAR's flags, so that the compiler keeps
  the MIR of every function ([Background](1-background.md#flags-pear-passes)).
- **`how_to_handle_this_crate`** tells the crate you ran the command in (`GlobalAnalysis`) from
  the others ([source][handling]).
- **The `match`** is the entire "no local half": only the crate you ran the command in gets our
  hook. Every other crate is compiled normally, with [`NoopCallbacks`].

### 3. `AfterAnalysis`, the hook

[`after_analysis`] is called by the compiler once the crate has been type-checked. `enter` makes
the `TyCtxt` available and passes it to `count_prints`.

## Install it

From the repository root:

```sh
cargo install --locked --path tutorial/3-build-your-own/print_counter
```

Use `--locked`, as for PEAR: the crate's `Cargo.lock` pins the dependency versions PEAR itself is
built with.

## Run it on one crate

`single_crate` has the shape of the example in [2.1](2-1-single-crate.md), with calls to `my_print`
added. `unused` is never called.

```rust
{{#include ../../3-build-your-own/single_crate/src/main.rs}}
```

```sh
cd tutorial/3-build-your-own/single_crate
cargo clean && cargo print-counter
```

```text
f3 calls my_print at src/main.rs:4:5: 4:16 (#0)
f1 calls my_print at src/main.rs:10:5: 10:16 (#0)
main calls my_print at src/main.rs:33:5: 33:16 (#0)
main calls my_print at src/main.rs:32:5: 32:16 (#0)
my_print is called from 4 places
```

The order of the lines can change from run to run.

![Call graph of single_crate, with four edges into my_print: two from main, one from f1, one from f3](img/print_counter.single_crate.svg)

- The count is the number of edges into `my_print`. `main` has two, one per call.
- `unused` is not in the graph, so its call on line 25 is not counted.

The picture comes from plain PEAR. That is the only reason `main` carries
`#[pear::analysis_entry]`; `print_counter` ignores it. The extra argument shades a function:

```sh
cargo clean && cargo pear
python3 ../../tools/pear2dot.py main.refined.pear.json my_print | dot -Tsvg -o main.refined.pear.svg
```

## Run it on two crates

`multi_crate` has the shape of the example in [2.3](2-3-two-crates.md), plus an indirect call.
`my_print` lives in `helper`. `a3` is reached only through the pointer passed to `a2`.

`helper/src/lib.rs`:

```rust
{{#include ../../3-build-your-own/multi_crate/helper/src/lib.rs}}
```

`app/src/main.rs`:

```rust
{{#include ../../3-build-your-own/multi_crate/app/src/main.rs}}
```

```sh
cd tutorial/3-build-your-own/multi_crate/app
cargo clean && cargo print-counter
```

```text
a3 calls my_print at src/main.rs:16:5: 16:16 (#0)
helper::h1 calls my_print at /path/to/pear/tutorial/3-build-your-own/multi_crate/helper/src/lib.rs:5:5: 5:16 (#0)
a2 calls my_print at src/main.rs:10:5: 10:16 (#0)
helper::h2 calls my_print at /path/to/pear/tutorial/3-build-your-own/multi_crate/helper/src/lib.rs:10:5: 10:16 (#0)
my_print is called from 4 places
```

![Call graph of multi_crate, with four edges into helper::my_print, from a2, a3, helper::h1 and helper::h2](img/print_counter.multi_crate.svg)

- The calls inside `helper` are counted. The analysis code has nothing in it about crates.
- The call in `a3` is counted only because refinement connects `g(x)` in `a2` to `a3`.
- `helper::unused` is public and compiled, but `main` cannot reach it. It is not counted.

[^backward]: The graph can also be walked backwards, from a function to its callers in your own
    crate (`find_reachable_edge_local_instances`), each flagged `is_refined()` if the chain passes
    an indirect call.

[^edges]: Precisely, it counts graph edges: a call in a generic function counts once per
    instantiation, and an indirect call counts if `my_print` is among its targets.

<!-- PEAR links are pinned to commit 9fb9325, rustc_plugin links to the submodule's commit 363e4c5,
     rustc links to 595bc6f (nightly-2024-01-06). -->
[`pear_backend`]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend
[`collect_from`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/reachability/collector.rs#L918-L931
[`refine_from`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/refiner/refiner.rs#L654-L660
[graph-api]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/refiner/refiner.rs#L165-L348
[handling]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L83-L106
[`NoopCallbacks`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L108-L110
[`rustc_plugin`]: https://github.com/artemagvanian/rustc_plugin/tree/363e4c5e241ed49959424b70d1911a6be2d47fa7
[`RustcPlugin`]: https://github.com/artemagvanian/rustc_plugin/blob/363e4c5e241ed49959424b70d1911a6be2d47fa7/crates/rustc_plugin/src/plugin.rs#L31-L62
[`cli_main`]: https://github.com/artemagvanian/rustc_plugin/blob/363e4c5e241ed49959424b70d1911a6be2d47fa7/crates/rustc_plugin/src/cli.rs#L47-L48
[`driver_main`]: https://github.com/artemagvanian/rustc_plugin/blob/363e4c5e241ed49959424b70d1911a6be2d47fa7/crates/rustc_plugin/src/driver.rs#L101-L102
[`after_analysis`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_driver_impl/src/lib.rs#L161-L192

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/3-build-your-own/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/3-build-your-own
