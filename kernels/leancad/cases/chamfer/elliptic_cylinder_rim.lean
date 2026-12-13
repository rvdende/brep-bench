import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.elliptic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let l := oval 10 6
  .ok (stacked #[l, l.map (atZ 6), l.map fun f => atZ 8 (Net.Path.beside f (-2))])

end Bench.chamfer.elliptic_cylinder_rim
