import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.cone_halved_through_its_apex

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 10) 5 0 ∩ halfSpace (vec (-1) 0 0) 0)

end Bench.singular.cone_halved_through_its_apex
