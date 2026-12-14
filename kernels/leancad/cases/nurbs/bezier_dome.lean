import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.bezier_dome

def solid (_ : Unit) : Res Net.Shape := .ok domeBlock

end Bench.nurbs.bezier_dome
