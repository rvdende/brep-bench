import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.nurbs_sphere

def solid (_ : Unit) : Res Solid := (splineBall o).side o

end Bench.geometry.nurbs_sphere
