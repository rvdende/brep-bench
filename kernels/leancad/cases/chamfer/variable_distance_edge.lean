import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.variable_distance_edge

def solid (_ : Unit) : Res Net.Shape :=
.ok (column #[0, 10] 5 fun i z => #[pt 0 0 z, pt 10 0 z, pt 10 (9 - z / 5) z, pt 8 10 z, pt 0 10 z][i]!)

end Bench.chamfer.variable_distance_edge
