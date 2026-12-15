use pear_backend::LocalAnalysis;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;

/// The local half. PEAR calls it on every function of every crate, and saves what it returns.
pub struct SaveBodies;

impl<'tcx> LocalAnalysis<'tcx> for SaveBodies {
    // TODO: replace `()` with a type that holds what Flowistry will need.
    type Output = ();

    fn perform_analysis(&self, _tcx: TyCtxt<'tcx>, _function: LocalDefId) -> Self::Output {
        todo!("the local half: return what must be saved about this function")
    }
}
