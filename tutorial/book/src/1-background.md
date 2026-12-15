# 1. Background

## PEAR overview

PEAR builds the call graph of a whole Rust program: which function may call which, across crates
(the standard library included) and through indirect calls. Its [thesis][pear-thesis] calls this
the *monomorphized call graph* (MCG); in the code it is `RefinedUsageGraph`.

A call graph answers nothing by itself. An **analysis** is a tool built on PEAR that uses the graph
to answer one question about a program:

| Analysis | Run as | What it does |
|---|---|---|
| Plain | `cargo pear` | Writes out the call graph from each entry point, and nothing more. For inspecting and testing PEAR itself. |
| [Scrutinizer](4-scrutinizer.md) | `cargo pear-scrutinizer` | Checks that a function cannot leak its arguments. [Sesame] uses it to vet code that handles private data. |
| [Sniffer] | separate repository | From annotated entry functions, reports reachable code, in any crate, that may break a chosen property: `unsafe` code, interior mutability, panics, or broken encapsulation. An audit aid. |

Building the graph is the hard part and is the same for every question, so PEAR is a library
([`pear_backend`]) and each analysis is a small client of it. Plain and Scrutinizer live in this
repository ([`pear_frontend`]); Sniffer does not.

### Local and global

An analysis has up to two halves ([`LocalAnalysis`], [`GlobalAnalysis`]):

| Half | Runs | Job |
|---|---|---|
| Local | on every function of every crate, while that crate is being compiled | write to disk what the analysis needs to know about that function |
| Global | once, at the end, in the crate you ran the analysis on | answer the question, using the call graph and what the local half wrote |

The local half is needed only when the global half wants something the compiler does not keep: the
compiler discards most of what it knows about a function once that function's crate is compiled
([Multi-crate compilation](#multi-crate-compilation)).

## The compilation pipeline

One `rustc` process compiles one crate through these representations ([overview]):

```
source → AST → HIR → THIR → MIR → LLVM IR → machine code
```

| IR | What it is | Used for |
|---|---|---|
| AST | parsed syntax | macro expansion, name resolution |
| [HIR] | desugared syntax tree | type checking, trait resolution |
| [THIR] | fully typed tree, one per body | building MIR |
| [MIR] | control-flow graph of basic blocks | borrow checking, optimization, monomorphization |

PEAR works on MIR. It touches HIR only to enumerate functions and read attributes.

## The MIR stages that matter

MIR goes through several [stages][mir-passes][^stages]. To a first approximation, two matter here:

| Stage | What it is | Used for |
|---|---|---|
| [`mir_promoted`] | input to the [borrow checker] ([`mir_borrowck`]) | what Scrutinizer's local half saves |
| [`optimized_mir`] | final form, after optimization | building the call graph |

Two properties of MIR that PEAR depends on:

- **Only the borrow checker sees lifetimes.** Every other form of MIR, including `optimized_mir`,
  has them erased.
- **A generic function has one body.** `foo::<u32>` and `foo::<String>` share the MIR of `foo<T>`.
  Each is an *instance*: that body plus concrete type arguments ([monomorphization]). Two instances
  can call different functions (`T::clone` is a different callee in each), so PEAR's call graph has
  one node per instance.

### Why lifetimes matter: Flowistry

[Flowistry] is a library that computes, inside one function, which values can influence which.
Scrutinizer uses it to follow a function's arguments.

- To follow a value through a reference, Flowistry must know what the reference may point to. It
  reads that off the lifetimes, which tie each reference to the data it may borrow from
  ([paper][flowistry-paper]).
- `optimized_mir` has no lifetimes, so an analysis built on Flowistry also needs
  [the borrow checker's version][borrowck-copy] of each body, which the compiler does not keep.
  Saving it is the job of that analysis's local half.

## Multi-crate compilation

- Cargo runs one `rustc` process per crate, in dependency order. Processes share only files.
- Each crate emits [metadata] (`.rmeta`): types, signatures, trait impls, and `optimized_mir` for
  *some* functions.
- By default that is only functions another crate may need to instantiate or inline (generic or
  `#[inline]` ones), and under `cargo check` almost none ([`should_encode_mir`]).
- Nothing earlier crosses: no HIR, no `mir_promoted`, no borrow-checker facts (the lifetime
  constraints it computes).
- Generic code is instantiated in the crate that uses it.
- The standard library ships precompiled, with the same partial MIR.

So from the last crate, a whole-program view is missing (a) MIR for most functions in dependencies
and std, and (b) all borrow-checker information for other crates. PEAR fixes (a) with flags and (b)
with its own cache files.

## Flags PEAR passes

Set in [`pear_backend/src/lib.rs`][pear-flags].

To cargo ([`modify_cargo`]):

| Flag | Effect |
|---|---|
| [`-Zbuild-std=std,core,alloc,proc_macro`][build-std] | rebuild the standard library from source, so the rustc flags below apply to it too |
| `--target=<host triple>` | required by `-Zbuild-std` |

To rustc, for every crate ([`modify_compiler_args`]):

| Flag | Effect |
|---|---|
| [`-Zalways-encode-mir`][always-encode-mir] | store `optimized_mir` for *every* function in metadata |
| [`-Zcrate-attr=...`][crate-attr], twice | register `pear` as a tool, which makes `#[pear::...]` attributes legal ([`register_tool`]) |

PEAR is built on [`rustc_plugin`][plugin-cli], which runs `cargo check` (type checking only, no
code generation) with the PEAR driver standing in for `rustc` on every crate[^plugin].

One more thing is set up that is not a flag: the driver hooks the borrow checker ([`config`]), so
that a local half can capture its copy of each body, and its facts[^consumers].

## What each crate gets

Decided per `rustc` invocation by [`how_to_handle_this_crate`]:

| Crate | Handling |
|---|---|
| build scripts | compiled normally |
| dependencies, including std | local analysis |
| the crate you ran `cargo pear` in (in a workspace, every member) | local analysis, then global analysis |

[^stages]: The chain is `mir_built → mir_const → mir_promoted →
    mir_drops_elaborated_and_const_checked → optimized_mir`. Each stage *steals* (consumes) the one
    before it, so anything wanted from an early stage must be saved while that stage still exists.

[^plugin]: Through [`RUSTC_WRAPPER`][rustc-wrapper]. It also uses its own target directory,
    `target/plugin-<toolchain>`, which keeps PEAR's build apart from the normal one.

[^consumers]: It overrides the `mir_borrowck` query and reads through the
    [`rustc_borrowck::consumers`] API.

<!-- rustc links are pinned to 595bc6f, the commit of nightly-2024-01-06. -->
[`mir_promoted`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_mir_transform/src/lib.rs#L317-L321
[`optimized_mir`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_mir_transform/src/lib.rs#L621-L624
[`mir_borrowck`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_borrowck/src/lib.rs#L112-L113
[borrowck-copy]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_borrowck/src/lib.rs#L191-L195
[`should_encode_mir`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_metadata/src/rmeta/encoder.rs#L1040-L1076
[always-encode-mir]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_session/src/options.rs#L1516-L1517
[crate-attr]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_session/src/options.rs#L1539-L1540
[`rustc_borrowck::consumers`]: https://github.com/rust-lang/rust/blob/595bc6f00369475047538fdae1ff8cea692ac385/compiler/rustc_borrowck/src/consumers.rs#L63-L91

<!-- PEAR links are pinned to commit 9fb9325; rustc_plugin links to the submodule's commit 363e4c5. -->
[`pear_backend`]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend
[`pear_frontend`]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend
[`LocalAnalysis`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/analysis/local_analysis.rs#L13-L47
[`GlobalAnalysis`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/analysis/global_analysis.rs#L3-L5
[pear-flags]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L66-L81
[`modify_cargo`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L66-L70
[`modify_compiler_args`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L72-L81
[`config`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L123-L127
[`how_to_handle_this_crate`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L89-L106
[plugin-cli]: https://github.com/artemagvanian/rustc_plugin/blob/363e4c5e241ed49959424b70d1911a6be2d47fa7/crates/rustc_plugin/src/cli.rs#L59-L86

<!-- Documentation (not versioned). -->
[overview]: https://rustc-dev-guide.rust-lang.org/overview.html
[HIR]: https://rustc-dev-guide.rust-lang.org/hir.html
[THIR]: https://rustc-dev-guide.rust-lang.org/thir.html
[MIR]: https://rustc-dev-guide.rust-lang.org/mir/index.html
[mir-passes]: https://rustc-dev-guide.rust-lang.org/mir/passes.html
[borrow checker]: https://rustc-dev-guide.rust-lang.org/borrow_check.html
[Monomorphization]: https://rustc-dev-guide.rust-lang.org/backend/monomorph.html
[metadata]: https://rustc-dev-guide.rust-lang.org/backend/libs-and-metadata.html
[build-std]: https://doc.rust-lang.org/cargo/reference/unstable.html#build-std
[`register_tool`]: https://github.com/rust-lang/rust/issues/66079
[rustc-wrapper]: https://doc.rust-lang.org/cargo/reference/environment-variables.html

<!-- Other projects. -->
[pear-thesis]: https://space.babman.io/pubs/artem-honors.pdf
[Sesame]: https://space.babman.io/pubs/sesame.pdf
[Sniffer]: https://space.babman.io/pubs/corinn-honors.pdf
[Flowistry]: https://github.com/willcrichton/flowistry
[flowistry-paper]: https://arxiv.org/abs/2111.13662
