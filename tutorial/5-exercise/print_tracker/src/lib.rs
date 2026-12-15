#![feature(rustc_private)]

extern crate polonius_engine;
extern crate rustc_borrowck;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_macros;
extern crate rustc_middle;
extern crate rustc_serialize;
extern crate rustc_span;
extern crate rustc_type_ir;

use std::{borrow::Cow, process::Command};

use pear_backend::{
    CrateHandling, GlobalAnalysis, GlobalAnalysisCallbacks, LocalAnalysis, LocalAnalysisCallbacks,
    NoopCallbacks,
};
use rustc_driver::{Compilation, RunCompiler};
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;
use rustc_plugin::{CrateFilter, RustcPlugin, RustcPluginArgs, Utf8Path};

/// The local half. PEAR calls it on every function of every crate, and saves what it returns.
pub struct SaveBodies;

impl<'tcx> LocalAnalysis<'tcx> for SaveBodies {
    // TODO: replace `()` with a type that holds what Flowistry will need.
    type Output = ();

    fn perform_analysis(&self, _tcx: TyCtxt<'tcx>, _function: LocalDefId) -> Self::Output {
        todo!("the local half: return what must be saved about this function")
    }
}

/// The global half. PEAR calls it once, in the crate you run the command in.
pub struct CountTracked;

impl<'tcx> GlobalAnalysis<'tcx> for CountTracked {
    fn perform_analysis(&self, _tcx: TyCtxt<'tcx>) -> Compilation {
        todo!("the global half: count the calls to `my_print` whose argument depends on `x`")
    }
}

pub struct PrintTracker;

impl RustcPlugin for PrintTracker {
    type Args = ();

    fn version(&self) -> Cow<'static, str> {
        env!("CARGO_PKG_VERSION").into()
    }

    fn driver_name(&self) -> Cow<'static, str> {
        "print-tracker-driver".into()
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
            CrateHandling::Noop => RunCompiler::new(&args, &mut NoopCallbacks).run(),
            CrateHandling::LocalAnalysis => {
                RunCompiler::new(&args, &mut LocalAnalysisCallbacks::new(SaveBodies)).run()
            }
            CrateHandling::GlobalAnalysis => {
                let mut callbacks = GlobalAnalysisCallbacks::new(CountTracked, SaveBodies);
                RunCompiler::new(&args, &mut callbacks).run()
            }
        }
    }
}
