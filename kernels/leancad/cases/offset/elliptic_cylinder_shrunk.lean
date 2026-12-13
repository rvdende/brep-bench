import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.elliptic_cylinder_shrunk

def solid (_ : Unit) : Res Net.Shape :=
  let l := (oval 5 3).map (Net.Path.beside · (-1))
  .ok (stacked #[l.map (atZ 1), l.map (atZ 9)])

end Bench.offset.elliptic_cylinder_shrunk
