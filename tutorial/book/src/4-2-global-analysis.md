# 4.2 Global analysis

[`ScrutinizerGlobalAnalysis`] runs once, in the crate you ran the command in. For each function
marked `#[pear::scrutinizer_pure]` or `#[pear::scrutinizer_impure]` ([source][select]):

1. It builds the refined call graph from that function with `collect_from` and `refine_from`, as
   in chapters [2](2-plain-pear.md) and [3](3-build-your-own.md) ([source][graph]).
2. It walks the graph from that function, tracking some of its parameters. `important_args` in the
   config picks them (`1` is the first parameter[^numbering]). Without it, all are tracked.

A marked function whose parameters include a `&mut`, a type parameter, a function pointer or a `dyn`
type is rejected before any walk ([source][precheck]). Otherwise, at each function the walk reaches
([`analyze_item`]):

| If the function | then |
|---|---|
| matches the allowlist in the config (regexes over function paths; empty here) | it is accepted |
| is foreign or an intrinsic, so has no body | **rejected** |
| writes through a raw pointer, or uses certain transmutes | **rejected**: it can change state that Flowistry does not model ([source][heuristics]) |
| is compiler-generated (drop glue, a shim) | it is passed through, to its callees |
| otherwise | ask Flowistry which calls receive tracked data, and continue into those calls |

To continue into a call, Scrutinizer finds its callees in PEAR's graph (one, or several for an
indirect call) and walks each, now tracking the parameters that received the data. A call that
receives no tracked data is not followed at all.

What that does on the examples:

| Function, tracking | Calls that receive tracked data | Next |
|---|---|---|
| `keeps`, `secret` | `mix(secret, public)`, in argument 0 | into `mix` |
| `mix`, `a` | none | accepted. `send(public)` was never followed, so `keeps` is accepted. |
| `leaks`, `secret` | `mix(secret, public)` and `send(m)`, both in argument 0 | `send` has no body: **rejected** |
| `leaks_by_reference`, `secret` | `send(slot)`, in argument 0 | `send` has no body: **rejected** |

And across crates:

| Function, tracking | Calls that receive tracked data | Next |
|---|---|---|
| `keeps`, `secret` | `helper::combine(secret, public)`, in argument 0 | into `combine` |
| `helper::combine`, `x` | none: `log(tag)` does not receive `x` | accepted. `log` and `send` are never visited. |
| `leaks`, `secret` | `helper::log(secret)`, in argument 0 | into `log` |
| `helper::log`, `x` | `send(x)`, in argument 0 | `send` has no body: **rejected** |

In the second table, Flowistry ran on bodies from `helper` while `app` was being compiled. That is
what the local half is for.

To check this yourself: `output.pear.log` lists the calls Flowistry reported for each function
visited, and `<function>.purity.pear.json` lists every function visited as `passing` or `failing`.

[^numbering]: `important_args` uses MIR's numbering, where `_0` is the return value and `_1` the
    first parameter. The tables below count call arguments from 0.

<!-- PEAR links are pinned to commit 9fb9325, Flowistry links to the submodule's commit 9a496f1,
     rustc_plugin links to the submodule's commit 363e4c5. -->
[`ScrutinizerGlobalAnalysis`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_global.rs#L90-L189
[select]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/selector/function.rs#L5-L46
[graph]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_global.rs#L142-L144
[precheck]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_global.rs#L123-L140
[`analyze_item`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/analyzer/analyzer.rs#L32-L204
[heuristics]: https://github.com/artemagvanian/pear/tree/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/analyzer/heuristics
