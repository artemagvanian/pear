# 2.2 An indirect call

The same program as in [2.1](2-1-single-crate.md), with one change: `f1` no longer names the
function it calls. It receives it as a function pointer. The code is in [`tutorial/2-plain-pear/indirect_crate/`].

```rust
{{#include ../../2-plain-pear/indirect_crate/src/main.rs}}
```

## The problem

Reading callees off the MIR, as in 2.1, stops working. The call in `f1`
(from `bodies/f1.mir.rs`):

```text
_0 = _3(_4) -> [return: bb1, unwind continue];
```

The callee is `_3`, the parameter `g`: a value, not a function. In `main`, meanwhile, `f3` is
never called. It is only turned into a pointer and passed along:

```text
_2 = f3 as fn(u32) -> u32 (PointerCoercion(ReifyFnPointer));
_1 = f1(const 3_u32, const 4_u32, move _2) -> [return: bb1, unwind continue];
```

## Two passes

PEAR always builds the graph in two passes and writes out the result of each.

| Pass | Output | Question it answers |
|---|---|---|
| 1. Reachability | `main.pear.json`, the *usage graph* | Which functions can the program use at all, and how is each used? |
| 2. Refinement | `main.refined.pear.json`, the *refined graph* | Which functions may each call invoke? |

### Pass 1: the usage graph

Starting from `main`, PEAR follows every *mention* of a function, whether or not it is a call
([source][collect]). Each edge records the kind of use ([`Usage`]). From `main.pear.json`:

```json
"fn f1": [],
"fn main": [
  { "item": "fn f2", "usage": "Call" },
  { "item": "fn f3", "usage": { "FnPtr": { "sig": "fn(u32) -> u32" } } },
  { "item": "fn f1", "usage": "Call" }
]
```

![Usage graph of indirect_crate: main uses f1 and f2 by call, and f3 as a function pointer](img/indirect_crate.usage.svg)

- `main → f3` is tagged `FnPtr` and carries the pointer's signature ([source][reify]).
- `f1` has no edges, because its one call names no function.

So the usage graph knows that `f3` may run, but it hangs `f3` on the function that *created*
the pointer, not on the one that *calls* through it.

### Pass 2: the refined graph

PEAR walks the calls from `main` a second time ([source][refine]):

- A call that names its callee becomes a `Concrete` edge, as in 2.1.
- A call through a function pointer becomes a `Refined` edge. Its targets are all the functions
  that pass 1 saw turned into a pointer (tagged `FnPtr` here) with the same signature as the call
  ([source][candidates]).

The call in `f1` has signature `fn(u32) -> u32`. The only match is `f3`. From
`main.refined.pear.json`:

```json
"f1": [
  {
    "Refined": {
      "instances": [
        "f3"
      ],
      "span": "src/main.rs:8:5: 8:9 (#0)",
      "terminator_span": "src/main.rs:8:5: 8:9 (#0)"
    }
  }
]
```

![Refined graph of indirect_crate: main calls f1 and f2, and f1 calls f3 indirectly](img/indirect_crate.refined.svg)

The edge to `f3` has moved from `main` to `f1`, where the call happens.

Calls through trait objects (`dyn Trait`) and boxed closures (`dyn Fn`) go through the same two
passes, matched by trait method and by signature ([source][virtual]).

## Imprecision

Refinement matches by signature across everything reachable from the entry. It does not track which pointer can
reach which call. [`tutorial/2-plain-pear/imprecise_crate/`] makes that visible. It adds `f4`, a second function
with the signature of `f3`, and a second pointer that is made and used entirely inside `f2`:

```rust
{{#include ../../2-plain-pear/imprecise_crate/src/main.rs}}
```

The usage graph records each pointer where it is made: `f3` in `main`, and `f4` in `f2`.

![Usage graph of imprecise_crate: main uses f3 as a function pointer, and f2 uses f4 as a function pointer](img/imprecise_crate.usage.svg)

The refined graph gives both calls both targets:

![Refined graph of imprecise_crate: f1 and f2 each have indirect edges to both f3 and f4](img/imprecise_crate.refined.svg)

| Call | Can actually call | The refined graph says |
|---|---|---|
| `g(c)` in `f1` | `f3` | `f3`, `f4` |
| `h(x)` in `f2` | `f4` | `f3`, `f4` |

- Both pointers have the signature `fn(u32) -> u32`, so both functions are targets of both calls.
- It makes no difference that the pointer in `f2` never leaves `f2`.

So a `Refined` edge means *may call*. It can list functions that are never called from that spot.

In the other direction, to a first approximation, the graph misses nothing: every function a call
can reach at run time is among its targets. The [thesis][pear-thesis] argues this, without a proof.
Three caveats:

- Only calls and drops make edges. A panic from a failed check, such as the overflow check of
  `+`, makes none[^assert].
- A call whose `instances` list is empty was not resolved[^unresolved].
- The entry should be a concrete function, with no type parameters and no `dyn` or
  function-pointer parameters[^entry].

[^assert]: In MIR such a check is an `Assert`, not a call. Pass 1 does record its panic function,
    which makes the usage graph much larger; the examples use `^`, `&` and `|` to keep that out.

[^unresolved]: One known case is a safe function used as an `unsafe fn` pointer.

[^entry]: Otherwise PEAR warns that the graph may be incomplete, and it crashes if a call in the
    entry depends on a type parameter.

<!-- PEAR links are pinned to commit 9fb9325. -->
[collect]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/reachability/collector.rs#L251-L339
[`Usage`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/reachability/collector.rs#L111-L156
[reify]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/reachability/collector.rs#L405-L422
[refine]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/refiner/refiner.rs#L524-L604
[candidates]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/refiner/refiner.rs#L401-L436
[virtual]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/refiner/refiner.rs#L502-L515

[pear-thesis]: https://space.babman.io/pubs/artem-honors.pdf

<!-- Tutorial files are linked on `main`: the commit that adds them also adds this page, so its hash cannot be written here. -->
[`tutorial/2-plain-pear/indirect_crate/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/2-plain-pear/indirect_crate
[`tutorial/2-plain-pear/imprecise_crate/`]: https://github.com/artemagvanian/pear/tree/main/tutorial/2-plain-pear/imprecise_crate
