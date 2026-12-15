# 4.3 Implementation details

Every call into Flowistry is in one function, [`compute_dependent_terminators`]. Given a function
and its tracked parameters, it returns the calls that receive tracked data, and in which arguments.

Three MIR terms: a *local* is a variable (`_3`); a *place* is a local plus any field accesses or
dereferences (`(*_4).0`); a *location* is the position of one statement or terminator.

**1. Handing Flowistry a saved body.** Flowistry takes anything that implements
[`FlowistryInput`]: a body, and an iterator over `subset_base`. Scrutinizer implements it for
`&ScrutinizerBody` ([source][input-impl]).

**2. Running the analysis** ([source][run-flow]):

```rust
let place_info = PlaceInfo::build(tcx, def_id, body_with_facts_ref);
let location_domain = place_info.location_domain().clone();

let results = {
    let analysis = FlowAnalysis::new(tcx, def_id, body_ref, place_info);
    engine::iterate_to_fixpoint(tcx, &body, location_domain, analysis)
};
```

| Call | What it does |
|---|---|
| `PlaceInfo::build` | works out what each reference may point to. The lifetime constraints are used here ([source][aliases]). |
| `FlowAnalysis::new`, `iterate_to_fixpoint` | the dataflow analysis. `results` holds, for every location in the body and every place, the locations and parameters that place depends on. |

These are the three calls that `compute_flow` itself makes. Scrutinizer makes them directly
because `compute_flow` takes rustc's own `BodyWithBorrowckFacts` and a `BodyId`, and neither
exists for a function from another crate.

**3. Asking about each call** ([source][query]):

```rust
let dependent_arg_indices = flowistry::infoflow::compute_dependencies(
    &results,
    targets,
    Direction::Backward,
)
```

- `targets` has one entry per argument: that argument's place, at the location of the call.
- `Direction::Backward` asks "what does this depend on".
- The answer is one set of `LocationOrArg` per argument. An argument receives tracked data if its
  set contains `LocationOrArg::Arg(p)` for a tracked parameter `p`.

**4. Crossing the call.** Step 3 yields a list of argument positions. Position `i` is local
`_(i+1)` in the callee, since `_0` is the return value ([source][cross]).

Two things about how this is put together:

- **Two MIRs, joined by source span.** Flowistry ran on the saved body, the borrow checker's. The
  graph was built from optimized MIR. To find the callees of a call that Flowistry reported,
  Scrutinizer looks for the graph edge with the same source span ([source][join]).
- **The lifetime of a loaded body.** Flowistry wants `'tcx` references, but a body that was just
  decoded is owned by the caller. Scrutinizer stretches the lifetime with two `transmute`s
  ([source][run-flow]).

Three known gaps in the port:

- Only arguments that are places are queried. A call with only constant arguments, or none, is
  never reported, so `if secret > 0 { send(1) }` is accepted.
- A call through an `Fn` trait passes its arguments as one tuple, so only the closure's first
  parameter gets tracked.
- Calls that share a source span, as inside a macro, are not told apart by the join.

<!-- PEAR links are pinned to commit 9fb9325, Flowistry links to the submodule's commit 9a496f1,
     rustc_plugin links to the submodule's commit 363e4c5. -->
[input-impl]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_local.rs#L99-L116
[`compute_dependent_terminators`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/important/compute.rs#L24-L122
[run-flow]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/important/compute.rs#L30-L41
[query]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/important/compute.rs#L50-L84
[cross]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/analyzer/analyzer.rs#L206-L211
[join]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/analyzer/analyzer.rs#L147-L181
[aliases]: https://github.com/artemagvanian/flowistry/blob/9a496f18b635978b48c2c1ac3a87a02bd1aaba77/crates/flowistry/src/mir/aliases.rs#L100-L125
