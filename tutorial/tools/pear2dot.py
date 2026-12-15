#!/usr/bin/env python3
"""Turn a graph written by `cargo pear` into Graphviz DOT.

    python3 pear2dot.py main.refined.pear.json | dot -Tsvg -o main.refined.pear.svg
    python3 pear2dot.py main.refined.pear.json my_print | dot -Tsvg -o out.svg

Any further arguments are function names to shade.

Accepts both files PEAR writes per entry point:

    <entry>.refined.pear.json   the refined call graph
    <entry>.pear.json           the usage graph

Drawing conventions:
    thick border    the entry point
    shaded          a function named on the command line
    solid edge      a direct call (one edge per call site)
    dashed edge     anything indirect, labelled with what it is
"""
import json
import sys

# Usage kinds that are not a direct use (mirrors `Node::is_indirect` in pear_backend).
INDIRECT_USAGES = {"StaticFn", "VtableItem", "FnTraitItem", "FnPtr", "StaticClosureShim"}


def refined_graph(graph):
    """Edges of a `RefinedUsageGraph`: (caller, callee, label, indirect)."""
    edges = []
    for caller, calls in graph["forward_edges"].items():
        for call in calls:
            ((kind, data),) = call.items()
            if kind == "Concrete":
                edges.append((caller, data["instance"], "", False))
            else:  # "Refined": one edge per candidate callee
                for callee in data["instances"] or ["(no candidate found)"]:
                    edges.append((caller, callee, "indirect", True))
    return graph["root"], edges


def usage_graph(graph):
    """Edges of a `UsageGraph`: (user, used, label, indirect)."""

    def name(item):
        return item[3:] if item.startswith("fn ") else item

    edges = []
    for user, uses in graph["forward_edges"].items():
        for use in uses:
            usage = use["usage"]
            kind = usage if isinstance(usage, str) else next(iter(usage))
            label = "" if kind == "Call" else kind
            edges.append((name(user), name(use["item"]), label, kind in INDIRECT_USAGES))
    used = {callee for _, callee, _, _ in edges}
    roots = [name(item) for item in graph["forward_edges"] if name(item) not in used]
    return (roots[0] if roots else None), edges


def quote(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def to_dot(root, edges, shaded):
    font = 'fontname="Helvetica,Arial,sans-serif"'
    lines = [
        "digraph pear {",
        '  bgcolor="white"; rankdir=TB; nodesep=0.5; ranksep=0.6;',
        f'  node [shape=box, style=rounded, color="#3d3d3a", fontcolor="#1a1a19", fontsize=13, margin="0.18,0.09", {font}];',
        f'  edge [color="#3d3d3a", fontcolor="#1a1a19", fontsize=11, arrowsize=0.8, {font}];',
    ]
    if root is not None:
        lines.append(f"  {quote(root)} [penwidth=2.6];")
    for name in shaded:
        lines.append(f'  {quote(name)} [style="rounded,filled", fillcolor="#e3e1d8"];')
    for source, target, label, indirect in sorted(edges):
        attrs = []
        if label:
            attrs.append(f"label={quote(' ' + label)}")
        if indirect:
            attrs.append("style=dashed")
        lines.append(f"  {quote(source)} -> {quote(target)}" + (f" [{', '.join(attrs)}]" if attrs else "") + ";")
    lines.append("}")
    return "\n".join(lines)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    with open(sys.argv[1]) as file:
        graph = json.load(file)
    root, edges = refined_graph(graph) if "root" in graph else usage_graph(graph)
    print(to_dot(root, edges, sys.argv[2:]))


if __name__ == "__main__":
    main()
