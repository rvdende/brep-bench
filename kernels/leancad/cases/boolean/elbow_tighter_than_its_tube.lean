import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.boolean.elbow_tighter_than_its_tube

def solid (_ : Unit) : Res Net.Shape :=
  -- The bend's axis along y; the disk, out along z from it, turned towards x.
  let bend : Frame := ⟨pt 0 0 0, pt 0 0 1, pt 1 0 0, pt 0 1 0⟩
  let turn := Net.turnedThrough bend #[.arc (18, 0) 20 0 (2 * Net.pi)] (degF 90)
  .ok (turn ∪ Net.rod (pt (-40) 0 18) (pt 0 0 18) 20 ∪ Net.rod (pt 18 0 (-40)) (pt 18 0 0) 20)

end Bench.boolean.elbow_tighter_than_its_tube
