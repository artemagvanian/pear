# 2.1 A single crate

The simplest case: one crate and only direct calls. The code is in [`tutorial/2-plain-pear/simple_crate/`].

```rust
{{#include ../../2-plain-pear/simple_crate/src/main.rs}}
```

`#[pear::analysis_entry]` marks the function the call graph starts from.

## Run it

```sh
cd tutorial/2-plain-pear/simple_crate
cargo clean && cargo pear
```

PEAR first compiles the standard library (about 10 seconds; it plays no part in this example), then
the crate. It prints `Starting PEAR analysis.` and writes these files, named after the entry point:

| File | Content |
|---|---|
| `main.refined.pear.json` | the call graph from `main` |
| `main.pear.json` | an intermediate graph. Here it has the same edges; [2.2](2-2-indirect-call.md) explains it. |
| `bodies/<function>.mir.rs` | the MIR of every function in the graph |

## What PEAR does

1. Cargo compiles the crate with `pear-driver` in place of `rustc`.
2. After type checking, the driver looks for functions marked `#[pear::analysis_entry]`
   ([source][entry]) and finds `main`.
3. It reads the MIR of `main` and collects the functions it calls.
4. It repeats step 3 on each of those, until no new function turns up.

The MIR of `main`, from `bodies/main.mir.rs` (declarations omitted):

```text
bb0: {
    _1 = f1(const 3_u32, const 4_u32) -> [return: bb1, unwind continue];
}

bb1: {
    _3 = Gt(_1, const 10_u32);
    _2 = f2(move _3) -> [return: bb2, unwind continue];
}

bb2: {
    _4 = BitOr(_1, _2);
    return;
}
```

`_0` is the return value; the other `_N` are parameters and local variables. A call always ends a
basic block (it is the block's *terminator*), and here each call names its callee: `f1`, then `f2`.
Those are the two edges out of `main`. The MIR of `f1` has one call, to `f3`. `f2` and `f3` have none.

## The call graph

`main.refined.pear.json`, with the two similar entries under `main` left out:

```json
{
  "root": "main",
  "forward_edges": {
    "f1": [
      {
        "Concrete": {
          "instance": "f3",
          "span": "src/main.rs:7:5: 7:10 (#0)",
          "terminator_span": "src/main.rs:7:5: 7:10 (#0)"
        }
      }
    ],
    "main": [ ... ]
  }
}
```

| Field | Meaning |
|---|---|
| `root` | the entry point |
| `forward_edges` | for each function, the calls it makes. `f2` and `f3` make none, so they have no entry. |
| `Concrete` | a call to one known function |
| `instance` | that function |
| `span`, `terminator_span` | where the call is in the source, as `file:line:column`[^spans] |

## Draw it

PEAR has no viewer of its own. [`tutorial/tools/pear2dot.py`] converts either JSON file to
[Graphviz] DOT, and `dot` renders it:

```sh
python3 ../../tools/pear2dot.py main.refined.pear.json | dot -Tsvg -o main.refined.pear.svg
```

It needs Python 3 and [Graphviz] ([setup](0-installation.md#drawing-graphs-optional)). The entry point is drawn with a thick border.

![Call graph of simple_crate: main calls f1 and f2, and f1 calls f3](img/simple_crate.refined.svg)

[^spans]: The two differ only for a method call, where `terminator_span` includes the receiver.
    Chapter 4 matches calls on `terminator_span`.

<!-- PEAR links are pinned to commit 9fb9325. -->
[entry]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/runner/dumping_global.rs#L49-L60
[Graphviz]: https://graphviz.org/download/

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/2-plain-pear/simple_crate/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/2-plain-pear/simple_crate
[`tutorial/tools/pear2dot.py`]: https://github.com/artemagvanian/pear/blob/main/tutorial/tools/pear2dot.py
