# 4. Scrutinizer: PEAR with Flowistry


[Scrutinizer] is the leakage check of [Sesame]. It rejects a function if a value that depends on
chosen arguments may be passed to code it cannot vouch for: a function with no body, or one that
mutates through a raw pointer. Returning such a value is allowed: Sesame keeps the result protected.
A rejection means only that a leak could not be ruled out.

This chapter describes the [port of Scrutinizer to PEAR][port][^original], as a case study in
combining PEAR with [Flowistry]. Each of the three has one job:

| | Works on | Contributes |
|---|---|---|
| Flowistry | one function at a time | which values depend on which |
| PEAR | the whole program | which functions each call may invoke, and every function's body, from any crate |
| Scrutinizer | the glue between them | carries "what is tracked" from caller to callee, and decides what to reject |

Flowistry on its own is run with [`compute_flow`], on a function of the crate being compiled. Two
things keep that from covering a whole program:

- It needs the borrow checker's body and lifetime facts, which exist only while the function's own
  crate is compiled ([Background](1-background.md#why-lifetimes-matter-flowistry)). PEAR's local
  half saves them.
- It stops at calls, approximating a callee from its signature: the result depends on every
  argument, and anything behind a `&mut` argument may change. PEAR's graph says where each call
  goes, so Scrutinizer can follow tracked data into the callee. What comes back out stays the
  approximation.

## The single-crate example

[`tutorial/4-scrutinizer/single_crate/`]. `send` is declared `extern`. It has no body, so whatever
is passed to it is out of sight.

```rust
{{#include ../../4-scrutinizer/single_crate/src/lib.rs}}
```

`scrutinizer-config.toml`, read from the directory you run in:

```toml
{{#include ../../4-scrutinizer/single_crate/scrutinizer-config.toml}}
```

```sh
cd tutorial/4-scrutinizer/single_crate
cargo clean && cargo pear-scrutinizer
```

```text
Starting PEAR-Scrutinizer analysis.
keeps passed; status = true and annotation = true
leaks passed; status = false and annotation = false
leaks_by_reference passed; status = false and annotation = false
```

`status` is Scrutinizer's verdict (`true`: no call that could leak the tracked argument was
found). `annotation` is what the attribute claims, and `passed` means the two agree.

## The two-crate example

[`tutorial/4-scrutinizer/multi_crate/`]. `send`, and everything that calls it, is in another crate.

`helper/src/lib.rs`:

```rust
{{#include ../../4-scrutinizer/multi_crate/helper/src/lib.rs}}
```

`app/src/lib.rs`:

```rust
{{#include ../../4-scrutinizer/multi_crate/app/src/lib.rs}}
```

```sh
cd tutorial/4-scrutinizer/multi_crate/app
cargo clean && cargo pear-scrutinizer
```

```text
Starting PEAR-Scrutinizer analysis.
keeps passed; status = true and annotation = true
leaks passed; status = false and annotation = false
```

`keeps` is the interesting one. `helper::combine` does send something, but not the argument that
carries `secret`.

Sections 4.1 to 4.3 follow the two halves of the analysis, then the code.

[^original]: The Sesame paper evaluates the standalone original, not this port.

<!-- PEAR links are pinned to commit 9fb9325, Flowistry links to the submodule's commit 9a496f1,
     rustc_plugin links to the submodule's commit 363e4c5. -->
[port]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer
[`compute_flow`]: https://github.com/artemagvanian/flowistry/blob/9a496f18b635978b48c2c1ac3a87a02bd1aaba77/crates/flowistry/src/infoflow/mod.rs#L69-L100

<!-- Other projects. -->
[Scrutinizer]: https://github.com/brownsys/scrutinizer
[Sesame]: https://space.babman.io/pubs/sesame.pdf
[Flowistry]: https://github.com/willcrichton/flowistry

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/4-scrutinizer/single_crate/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/4-scrutinizer/single_crate
[`tutorial/4-scrutinizer/multi_crate/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/4-scrutinizer/multi_crate
