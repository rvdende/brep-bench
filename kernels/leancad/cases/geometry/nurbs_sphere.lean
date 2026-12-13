import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.nurbs_sphere

def solid (_ : Unit) : Res Net.Shape := .ok { Net.ball (pt 0 0 0) 5 with plain := true }

end Bench.geometry.nurbs_sphere
