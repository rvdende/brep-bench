import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.elliptic_hole_rim

def solid (_ : Unit) : Res Net.Shape :=
  let l := oval 6 3
  -- (The slope goes on past the top, the wall past the bottom.)
  let hole := stacked #[l.map (atZ (-1)), l.map (atZ 3), l.map fun f => atZ 5 (Net.Path.beside f 2)]
  .ok (Net.box (pt (-15) (-10) 0) (pt 15 10 4) \ ⟨hole.skins, fun p =>
    max (max (-1 - p.z) (p.z - 5)) (ovalFar 6 3 p - max 0 (p.z - 3)), false⟩)

end Bench.chamfer.elliptic_hole_rim
