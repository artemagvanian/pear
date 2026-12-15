#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

use std::{borrow::Cow, process::Command};

use pear_backend::{collect_from, refine_from, CrateHandling, NoopCallbacks};
use rustc_driver::{Compilation, RunCompiler};
use rustc_interface::{interface::Compiler, Queries};
use rustc_middle::{
    mir::mono::MonoItem,
    ty::{Instance, TyCtxt},
};
use rustc_plugin::{CrateFilter, RustcPlugin, RustcPluginArgs, Utf8Path};
use rustc_span::Symbol;

fn count_prints(tcx: TyCtxt) {
    let (main, _) = tcx.entry_fn(()).expect("the crate has no main function");
    let main = Instance::mono(tcx, main);
    let (reachable, _) = collect_from(tcx, MonoItem::Fn(main));
    let graph = refine_from(main, reachable, tcx);

    let mut count = 0;
    for caller in graph.instances() {
        for call in graph.get_forward_edges(&caller) {
            for callee in call.instances() {
                if tcx.opt_item_name(callee.def_id()) == Some(Symbol::intern("my_print")) {
                    println!("{caller} calls my_print at {:?}", call.span());
                    count += 1;
                }
            }
        }
    }
    println!("my_print is called from {count} places");
}

struct AfterAnalysis;

impl rustc_driver::Callbacks for AfterAnalysis {
    fn after_analysis<'tcx>(&mut self, _: &Compiler, queries: &'tcx Queries<'tcx>) -> Compilation {
        queries.global_ctxt().unwrap().enter(count_prints);
        Compilation::Continue
    }
}

pub struct PrintCounter;

impl RustcPlugin for PrintCounter {
    type Args = ();

    fn version(&self) -> Cow<'static, str> {
        env!("CARGO_PKG_VERSION").into()
    }

    fn driver_name(&self) -> Cow<'static, str> {
        "print-counter-driver".into()
    }

    fn args(&self, _: &Utf8Path) -> RustcPluginArgs<()> {
        RustcPluginArgs { args: (), filter: CrateFilter::AllCrates }
    }

    fn modify_cargo(&self, cargo: &mut Command, _: &()) {
        pear_backend::modify_cargo(cargo);
    }

    fn run(self, mut args: Vec<String>, _: ()) -> rustc_interface::interface::Result<()> {
        pear_backend::modify_compiler_args(&mut args);
        match pear_backend::how_to_handle_this_crate(&mut args) {
            CrateHandling::GlobalAnalysis => RunCompiler::new(&args, &mut AfterAnalysis).run(),
            _ => RunCompiler::new(&args, &mut NoopCallbacks).run(),
        }
    }
}
