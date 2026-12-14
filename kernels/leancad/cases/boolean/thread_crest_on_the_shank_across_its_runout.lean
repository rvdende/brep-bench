import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.boolean.thread_crest_on_the_shank_across_its_runout

def solid (_ : Unit) : Res Net.Shape :=
  let k := (3.0 : Float).sqrt; let r1 := 4 - 5 * k * 1.25 / 16
  -- From a turn and more below to as much above, and cut square.
  let ridge := threadRidge 1.25 r1 4 5 (fun r => 1.25 / 16 + (4 - r) / k) 0 18
  let span := Net.rod (pt 0 0 6.25) (pt 0 0 15.625) 5
  let shank := Net.turned (.along (pt 0 0 0) (pt 0 0 1)) (Net.outline #[(0, 0), (4, 0), (4, 7.5), (r1, 10.625), (r1, 18.125), (0, 18.125)])
  .ok (shank ∪ (ridge ∩ span))

end Bench.boolean.thread_crest_on_the_shank_across_its_runout
