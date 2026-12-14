import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.nurbs_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let w := (0.5 : Float).sqrt
  let c : Net.Nurbs := ⟨2, #[0, 0, 0, 1/4, 1/4, 1/2, 1/2, 3/4, 3/4, 1, 1, 1],
    #[⟨pt 5 0 0, 1⟩, ⟨pt 5 5 0, w⟩, ⟨pt 0 5 0, 1⟩, ⟨pt (-5) 5 0, w⟩, ⟨pt (-5) 0 0, 1⟩, ⟨pt (-5) (-5) 0, w⟩, ⟨pt 0 (-5) 0, 1⟩, ⟨pt 5 (-5) 0, w⟩, ⟨pt 5 0 0, 1⟩]⟩
  let tall := standing c.spans 0 14
  .ok ((tall ∩ floorAt 10 9).rounded (Net.ways tall (floorAt 10 9) 1 false) 1.5)

end Bench.fillet.nurbs_cylinder_rim
