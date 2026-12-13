import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.rounded_frustum_top_round_deleted

def solid (_ : Unit) : Res Solid := do
(← roundedFrustum 1.5 1.5).edited (without fun s => match s with | .torus c .. => (c.z - 3).sign > 0 | _ => false)

end Bench.edit.rounded_frustum_top_round_deleted
