import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.bezier_dome

def solid (_ : Unit) : Res Net.Shape := .ok ⟨Net.under bezierDome 0, fun _ => 1, true⟩

end Bench.nurbs.bezier_dome
