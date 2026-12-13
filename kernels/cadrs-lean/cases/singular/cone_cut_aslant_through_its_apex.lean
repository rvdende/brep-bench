import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.cone_cut_aslant_through_its_apex

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 10) 5 0 ∩ halfSpace (vec 4 0 1) 10)

end Bench.singular.cone_cut_aslant_through_its_apex
