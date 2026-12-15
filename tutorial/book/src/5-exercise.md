# 5. Exercise: track one variable

Combine chapters [3](3-build-your-own.md) and [4](4-scrutinizer.md). Chapter 3 counted every call
to `my_print` that `main` can reach. Now count only the calls whose argument depends on `x`, the
variable of that name in `main`.

"Depends on" is Flowistry's notion: the argument is `x`, a copy of `x`, computed from `x`, or
assigned under a branch on `x`.

With an `unsafe` block in place of `my_print`, this is the variable-level check that
[Sniffer's thesis][sniffer-thesis] leaves as future work, with two differences: the sink is a
region of a body, not a call, and Flowistry cannot say what a raw pointer points to.

Everything is in [`tutorial/5-exercise/`]:

| Directory | Content |
|---|---|
| `print_tracker/` | a stub of the analysis, with two `todo!()`s for you to fill in |
| `single_crate/` | test 1 |
| `multi_crate/` | test 2: two crates and an indirect call |

## Test 1: one crate

```rust
{{#include ../../5-exercise/single_crate/src/main.rs}}
```

The answer is **3**. Chapter 3's counter reports 6 on this crate.

![Call graph of the single-crate test, with six edges into my_print](img/exercise.single_crate.svg)

| Call | Its argument | Counts |
|---|---|---|
| `my_print(x)` in `main` | `x` | yes |
| `my_print(y)` in `main` | `y` | no |
| `my_print(b)` in `f1` | `y`, received as `b` | no |
| `my_print(v)` in `f3` | `x`, passed down through `f1` | yes |
| `my_print(v)` in `f2` | `y` | no |
| `my_print(z)` in `main` | the result of `f1(x, y)` | yes: a call's result depends on all its arguments |

## Test 2: two crates

`helper/src/lib.rs`:

```rust
{{#include ../../5-exercise/multi_crate/helper/src/lib.rs}}
```

`app/src/main.rs`:

```rust
{{#include ../../5-exercise/multi_crate/app/src/main.rs}}
```

The answer is **3**. Chapter 3's counter reports 5.

![Call graph of the two-crate test, with five edges into helper::my_print](img/exercise.multi_crate.svg)

| Call | Its argument | Counts |
|---|---|---|
| `my_print(w)` in `helper::h1` | `y` | no |
| `my_print(v)` in `helper::h2` | `x`, across the crate boundary | yes |
| `my_print(v)` in `a3` | `x`, through the function pointer in `a2` | yes |
| `my_print(v)` in `a4` | `y` | no |
| `my_print(p)` in `main` | the result of `a1(x, y)` | yes |

## The stub

`print_tracker/` is laid out like chapter 3's crate, with the analysis split by half:

| File | Content | State |
|---|---|---|
| `src/local.rs` | `SaveBodies`, the local half | `todo!()` |
| `src/global.rs` | `CountTracked`, the global half | `todo!()` |
| `src/lib.rs`, `src/bin/`, `Cargo.toml` | the setup | done |

`src/local.rs`:

```rust
{{#include ../../5-exercise/print_tracker/src/local.rs}}
```

`src/global.rs`:

```rust
{{#include ../../5-exercise/print_tracker/src/global.rs}}
```

`src/lib.rs`. It differs from chapter 3's in `run`, which now uses PEAR's own callbacks,
`LocalAnalysisCallbacks` and `GlobalAnalysisCallbacks`. They call your local half on every
function, save what it returns, and let the borrow checker's output be read ([source][callbacks]).

```rust
{{#include ../../5-exercise/print_tracker/src/lib.rs}}
```

`Cargo.toml` adds Flowistry, and `rustc_utils` for reading the borrow checker's output[^patch]:

```toml
{{#include ../../5-exercise/print_tracker/Cargo.toml}}
```

Build and run it as in chapter 3, from the repository root. Reinstall after every change[^lock].

```sh
cargo install --locked --path tutorial/5-exercise/print_tracker
cd tutorial/5-exercise/single_crate
cargo clean && cargo print-tracker
```

As it stands, the run stops in the first crate compiled:

```text
thread 'rustc' panicked at src/local.rs:13:9:
not yet implemented: the local half: return what must be saved about this function
error: could not compile `core` (lib)
```

## Hints

<details>
<summary>The local half</summary>

- Save what Scrutinizer saves: the borrow checker's body and `subset_base`
  ([chapter 4](4-1-local-analysis.md), [source][scr-local]).
- The type you save needs `#[derive(TyEncodable, TyDecodable)]`, from `rustc_macros`.
- Clean the body the way Scrutinizer does before returning it. Otherwise writing it out panics.

</details>

<details>
<summary>Starting the global half</summary>

- Begin as chapter 3 does: find `main`, then `collect_from` and `refine_from`.
- Load a function's saved value with
  `<SaveBodies as LocalAnalysis>::load_local_analysis_results(tcx, def_id)`. It is an `Err` for a
  function with no saved body: a foreign function, or a compiler-generated one such as drop glue.
- `global.rs` needs `crate::local::SaveBodies` and the type it saves.

</details>

<details>
<summary>Calling Flowistry</summary>

- Implement `FlowistryInput` for a reference to your saved type.
- Then make the calls shown in [chapter 4](4-3-implementation.md)
  ([source][scr-compute]).
- Flowistry wants a `&'tcx` reference to the body. `Box::leak` is a simple way to get one.
- An argument that is a constant has no place. Skip it, but keep the argument positions.

</details>

<details>
<summary>Tracking <code>x</code></summary>

- In `main`, `x` is a local variable, not a parameter. In the *saved* body, `var_debug_info` maps
  the name to its local. (In the optimized MIR that `cargo pear` prints, `x` is a constant.)
- An argument depends on `x` if its dependency set contains `LocationOrArg::Location(l)`, where
  `l` is a statement that assigns to that local. Walk `body.basic_blocks` to find them: a
  `Location` is a block and a statement index.
- Below `main`, you track parameters, as Scrutinizer does: look for `LocationOrArg::Arg`.

</details>

<details>
<summary>Following calls</summary>

- The callees of a call are in the graph: `graph.get_forward_edges(&function)`.
- Match a graph edge to the call in your saved body by source span:
  `edge.terminator_span().source_equal(terminator.source_info.span)`.
- If the callee is `my_print`, count the call. Otherwise go into it, tracking the parameters that
  received the data.
- Count each call once, and remember which (function, tracked parameters) pairs you have already
  visited.

</details>

[^patch]: Inside this repository, cargo resolves Flowistry's `workspace = true` dependencies against
    PEAR's root `Cargo.toml`, so Flowistry uses PEAR's `rustc_utils`. In a crate outside it,
    Flowistry takes `rustc_utils` from crates.io, and the build fails with mismatched
    `LocationOrArg` types. Add a `[patch.crates-io]` entry that points `rustc_utils` at the fork.

[^lock]: If you add a dependency, first run `cargo build` in `print_tracker/`, so that `Cargo.lock`
    picks it up.

<!-- PEAR links are pinned to commit 9fb9325. -->
[callbacks]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L112-L185
[scr-local]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_local.rs#L15-L116
[scr-compute]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/important/compute.rs#L24-L122

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[sniffer-thesis]: https://space.babman.io/pubs/corinn-honors.pdf
[`tutorial/5-exercise/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/5-exercise
