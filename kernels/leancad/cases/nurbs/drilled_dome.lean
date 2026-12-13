import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.drilled_dome

def solid (_ : Unit) : Res Net.Shape := .ok (domeBlock \ Net.rod (pt 12 8 (-3)) (pt 12 8 25) 3)

end Bench.nurbs.drilled_dome
