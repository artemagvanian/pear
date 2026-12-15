use pear_backend::GlobalAnalysis;
use rustc_driver::Compilation;
use rustc_middle::ty::TyCtxt;

/// The global half. PEAR calls it once, in the crate you run the command in.
pub struct CountTracked;

impl<'tcx> GlobalAnalysis<'tcx> for CountTracked {
    fn perform_analysis(&self, _tcx: TyCtxt<'tcx>) -> Compilation {
        todo!("the global half: count the calls to `my_print` whose argument depends on `x`")
    }
}
