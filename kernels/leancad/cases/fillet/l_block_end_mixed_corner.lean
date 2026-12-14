import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.l_block_end_mixed_corner

def solid (_ : Unit) : Res Net.Shape :=
  let l := Net.extruded (sideways 10) (Net.rounded #[((0, 0), 0), ((20, 0), 0), ((20, 6), 0), ((6, 6), 2), ((6, 20), 0), ((0, 20), 0)]) 0 10
  -- The inner of its end's edges: the two about the rounded corner, and that corner's.
  let inner := Net.ways l (Net.halfSpace (pt 10 0 10) (pt 0 (-1) 0) 22) 2 false fun p => p.x > 3 && p.z > 3 && p.x < 17 && p.z < 17
  .ok (l.rounded inner 3)

end Bench.fillet.l_block_end_mixed_corner
