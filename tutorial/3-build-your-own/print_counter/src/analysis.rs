use pear_backend::{collect_from, refine_from, Node, RefinedNode, RefinedUsageGraph, UsageGraph};
use rustc_hash::FxHashSet;
use rustc_middle::{
    mir::mono::MonoItem,
    ty::{Instance, TyCtxt},
};
use rustc_span::{def_id::DefId, Span, Symbol};

pub fn count_prints<'tcx>(tcx: TyCtxt<'tcx>) {
    let main_id: DefId = tcx.entry_fn(()).expect("the crate has no main function").0;
    let main: Instance<'tcx> = Instance::mono(tcx, main_id);
    let (reachable, _): (FxHashSet<Node<'tcx>>, UsageGraph<'tcx>) =
        collect_from(tcx, MonoItem::Fn(main));
    let graph: RefinedUsageGraph<'tcx> = refine_from(main, reachable, tcx);

    let mut count: usize = 0;
    let callers: FxHashSet<Instance<'tcx>> = graph.instances();
    for caller in callers {
        let calls: FxHashSet<RefinedNode<'tcx>> = graph.get_forward_edges(&caller);
        for call in calls {
            let callees: Vec<Instance<'tcx>> = call.instances();
            for callee in callees {
                let name: Option<Symbol> = tcx.opt_item_name(callee.def_id());
                if name == Some(Symbol::intern("my_print")) {
                    let span: Span = call.span();
                    println!("{caller} calls my_print at {span:?}");
                    count += 1;
                }
            }
        }
    }
    println!("my_print is called from {count} places");
}
