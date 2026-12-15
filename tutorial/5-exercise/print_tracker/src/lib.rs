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

mod global;
mod local;

use std::{borrow::Cow, process::Command};

use global::CountTracked;
use local::SaveBodies;
use pear_backend::{CrateHandling, GlobalAnalysisCallbacks, LocalAnalysisCallbacks, NoopCallbacks};
use rustc_driver::RunCompiler;
use rustc_plugin::{CrateFilter, RustcPlugin, RustcPluginArgs, Utf8Path};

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
