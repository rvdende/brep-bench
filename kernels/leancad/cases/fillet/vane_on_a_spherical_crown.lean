import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.vane_on_a_spherical_crown

def solid (_ : Unit) : Res Net.Shape :=
  let z := 3 - 100 * (63.0 : Float).sqrt
  let disc := Net.turned (.along (pt 0 0 0) (pt 0 0 1)) #[.line (0, 0) (100, 0), .line (100, 0) (100, 3), .arc (0, z) 800 (0.125 : Float).acos (pi / 2)]
  let vane := Net.extruded {} (Net.belted #[((22, 0), 2), ((88, 0), 2)]) 1 31
  .ok ((disc ∪ vane).filled (Net.ways vane disc 2 true fun p => p.z > 3) 3)

end Bench.fillet.vane_on_a_spherical_crown
