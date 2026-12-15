# 2.3 Two crates

`app` depends on `helper`, and the call chain crosses between them:
`main → a1 → helper::h1 → helper::h2`. The code is in [`tutorial/2-plain-pear/two_crates/`].

[`helper/src/lib.rs`]:

```rust
{{#include ../../2-plain-pear/two_crates/helper/src/lib.rs}}
```

[`app/src/main.rs`]:

```rust
{{#include ../../2-plain-pear/two_crates/app/src/main.rs}}
```

## Run it

```sh
cd tutorial/2-plain-pear/two_crates/app
cargo clean && cargo pear
```

Run it in `app`, the crate that holds the entry point. The output files land there too.

## What PEAR does

Cargo compiles `helper` first, then `app`, each in its own `pear-driver` process.

| Crate | What happens |
|---|---|
| `helper` | Compiled with `-Zalways-encode-mir`, so the MIR of `h1` and `h2` is stored in its metadata. No graph is built: PEAR looks for entry points only in the crate you ran it in ([source][handling]). |
| `app` | The graph is built from `main`, exactly as in [2.1](2-1-single-crate.md). |

The one new situation is the call in `a1` (from `bodies/a1.mir.rs`):

```text
_0 = helper::h1(_1) -> [return: bb1, unwind continue];
```

To follow it, PEAR needs the MIR of `h1`, which belongs to another crate. It asks the compiler
for it ([source][instance-mir]), and the compiler loads it from `helper`'s `.rmeta`. PEAR's own
code does not distinguish a function in another crate from a local one. `h2` is reached the same
way, although it is private to `helper`.

## The call graph

```sh
python3 ../../../tools/pear2dot.py main.refined.pear.json | dot -Tsvg -o main.refined.pear.svg
```

![Call graph of the two crates: main calls a1 and a2, a1 calls helper::h1, which calls helper::h2](img/two_crates.refined.svg)

The JSON has the same shape as before. Functions from another crate carry the crate name
(`helper::h1`), and their spans are absolute paths.

## Why the flag is needed

Without `-Zalways-encode-mir`, `helper`'s metadata would hold no MIR for `h1` or `h2`
([Background](1-background.md#multi-crate-compilation)), and the walk could not get past `a1`.

## A leftover: the local step

Plain PEAR also registers a local half, [`CachedBodyAnalysis`], which saves the MIR of every
function to disk while each crate is compiled. Its output is never read[^loader], because
`-Zalways-encode-mir` already makes the compiler keep every body. [Chapter 4](4-scrutinizer.md)
shows an analysis that does need its local half.

[^loader]: The loader, [`substituted_mir`], has no callers.

<!-- PEAR links are pinned to commit 9fb9325. -->
[handling]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L89-L106
[instance-mir]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/reachability/collector.rs#L879-L897
[`CachedBodyAnalysis`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/runner/caching_local.rs#L10-L18
[`substituted_mir`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/runner/util.rs#L10-L14

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/2-plain-pear/two_crates/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/2-plain-pear/two_crates
[`helper/src/lib.rs`]: https://github.com/artemagvanian/pear/blob/main/tutorial/2-plain-pear/two_crates/helper/src/lib.rs
[`app/src/main.rs`]: https://github.com/artemagvanian/pear/blob/main/tutorial/2-plain-pear/two_crates/app/src/main.rs
