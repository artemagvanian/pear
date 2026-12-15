#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_hash;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

mod analysis;

use std::{borrow::Cow, process::Command};

use pear_backend::{CrateHandling, NoopCallbacks};
use rustc_driver::{Compilation, RunCompiler};
use rustc_interface::{interface::Compiler, Queries};
use rustc_plugin::{CrateFilter, RustcPlugin, RustcPluginArgs, Utf8Path};

struct AfterAnalysis;

impl rustc_driver::Callbacks for AfterAnalysis {
    fn after_analysis<'tcx>(&mut self, _: &Compiler, queries: &'tcx Queries<'tcx>) -> Compilation {
        queries.global_ctxt().unwrap().enter(analysis::count_prints);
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
