# 4.1 Local analysis

Scrutinizer's local half, [`ScrutinizerLocalAnalysis`], runs on every function of every crate while
that crate is compiled. For each function it saves a [`ScrutinizerBody`]:

| Field | Content | Used for |
|---|---|---|
| `body` | the function's MIR, as the borrow checker saw it | Flowistry runs on it |
| `input_facts.subset_base` | lifetime constraints: pairs `('a, 'b)` meaning `'a` outlives `'b` | how Flowistry knows what a reference may point to |

- **Where it comes from.** [`get_body_with_borrowck_facts`], the same call a standalone Flowistry
  tool makes ([source][retrieve]). It works in every crate because PEAR's callbacks install the
  query override it depends on ([source][override]).
- **What is cut.** Of the borrow checker's facts, only `subset_base` is kept. A few things that
  cannot be written out for another crate are stripped from the body ([source][clean])[^cut]. One
  of them matters for unsafe-code work: the record of which code is inside an `unsafe` block. An
  analysis of unsafe code must save that itself. Sniffer finds `unsafe` in HIR instead, which also
  exists only while its crate is compiled.
- **Where it goes.** One file per function[^per-def], in a `.pear_cache` directory beside the
  crate's compiled output.

After the two-crate run:

```text
libhelper-<hash>.pear_cache/    combine  log
libapp-<hash>.pear_cache/       keeps  leaks
```

- The files of `helper` were written while `helper` was compiled. They are read later, while `app`
  is compiled.
- `send` has no file, because it has no body. The global half rejects a function that passes
  tracked data to it.

The lifetime constraints earn their place in `leaks_by_reference`. They are what tells Flowistry
that writing through `r` changes `slot`. Without them it does not connect `secret` to `send(slot)`.

[^cut]: `FakeRead` statements, and each source scope's `local_data`. On this toolchain the latter
    holds the enclosing `unsafe` block.

[^per-def]: Per function definition, not per instance: look one up with `instance.def_id()`.

<!-- PEAR links are pinned to commit 9fb9325, Flowistry links to the submodule's commit 9a496f1,
     rustc_plugin links to the submodule's commit 363e4c5. -->
[`ScrutinizerLocalAnalysis`]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_local.rs#L15-L23
[retrieve]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_local.rs#L47-L66
[clean]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_frontend/src/analysis/scrutinizer/scrutinizer_local.rs#L68-L85
[override]: https://github.com/artemagvanian/pear/blob/9fb93253c2e09b20e5b48b0c0b27cd38948198f2/pear_backend/src/lib.rs#L122-L127
[`get_body_with_borrowck_facts`]: https://github.com/artemagvanian/rustc_plugin/blob/363e4c5e241ed49959424b70d1911a6be2d47fa7/crates/rustc_utils/src/mir/borrowck_facts.rs#L106-L130
