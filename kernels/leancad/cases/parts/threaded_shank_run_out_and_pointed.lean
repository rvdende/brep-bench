import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.parts.threaded_shank_run_out_and_pointed

-- (Under z = 0.5 the ridge is within the plain shank, so where it starts there is no matter.)
def solid (_ : Unit) : Res Net.Shape :=
  let k := (3.0 : Float).sqrt; let r1 := 3 - 5 * k / 16; let tip := r1 - 0.2
  let ridge := threadRidge 1 r1 3 0.5 (fun r => 1/16 + (3 - r) / k) (-2) 36
  let keep := lathed #[(0, 0.25), (4, 0.25), (4, 12 + tip), (tip, 16), (0, 16)]
  .ok (lathed #[(0, 0), (3, 0), (3, 0.5), (r1, 3), (r1, 15.8), (tip, 16), (0, 16)] ∪ (ridge ∩ keep))

end Bench.parts.threaded_shank_run_out_and_pointed
