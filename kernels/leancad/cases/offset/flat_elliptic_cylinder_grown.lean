import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.flat_elliptic_cylinder_grown

def solid (_ : Unit) : Res Net.Shape :=
.ok (roundedPrism ((oval 10 2).map fun f => (f, Net.Path.out f)) (pt 0 0 0) 0 10 1)

end Bench.offset.flat_elliptic_cylinder_grown
