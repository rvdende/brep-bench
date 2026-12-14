import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drafted_slot_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let k := (3 * pi / 180).tan
  -- The slot's section at each of its heights, from its tip 4 off the axis out.
  let slot := Net.layered ⟨pt 4 0 0, pt 0 1 0, pt 0 0 1, pt 1 0 0⟩
    (fun z => let r := 1 - (8 - z) * k; Net.belted #[((-1.5, 0), r), ((1.5, 0), r)]) 0 8
  .ok (threaded 6 (-90) 1350 slot)

end Bench.swept.drafted_slot_screwed_through_rod
