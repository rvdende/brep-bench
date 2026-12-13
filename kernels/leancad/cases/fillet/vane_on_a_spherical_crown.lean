import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.vane_on_a_spherical_crown

def solid (_ : Unit) : Res Net.Shape :=
  let z := 3 - 100 * (63.0 : Float).sqrt
  let disc := Net.turned (.along (pt 0 0 0) (pt 0 0 1)) #[.line (0, 0) (100, 0), .line (100, 0) (100, 3), .arc (0, z) 800 (0.125 : Float).acos (pi / 2)]
  let l := #[Net.line (pt 22 (-2) 0) (pt 88 (-2) 0), arcOf (pt 88 0 0) 2 (-90) 90, Net.line (pt 88 2 0) (pt 22 2 0), arcOf (pt 22 0 0) 2 90 270]
  let vane : Shape := ⟨(stacked #[l.map (atZ 1), l.map (atZ 31)] (pt 55 0 0)).skins, fun p =>
    max ((pt (p.x - max 22 (min 88 p.x)) p.y 0).len - 2) (max (1 - p.z) (p.z - 31)), false⟩
  .ok ((disc ∪ vane).filled (Net.ways (wallsOf vane 4) disc 2 true fun p => p.z > 3) 3)

end Bench.fillet.vane_on_a_spherical_crown
