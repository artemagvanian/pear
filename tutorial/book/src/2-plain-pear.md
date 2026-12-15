# 2. Plain PEAR (Call graphs)

Plain PEAR is the analysis that builds the call graph, writes it out, and stops. You run it with
`cargo pear`. The sections below walk through it on small crates, one new idea at a time:

| Section | Example | What it adds |
|---|---|---|
| [2.1 A single crate](2-1-single-crate.md) | `simple_crate` | running PEAR, reading the graph, drawing it |
| [2.2 An indirect call](2-2-indirect-call.md) | `indirect_crate`, `imprecise_crate` | the two passes, refinement, and its imprecision |
| [2.3 Two crates](2-3-two-crates.md) | `two_crates` | following calls into another crate |

The examples are in [`tutorial/2-plain-pear/`]. They assume PEAR is installed ([0. Installation](0-installation.md)).

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/2-plain-pear/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/2-plain-pear
