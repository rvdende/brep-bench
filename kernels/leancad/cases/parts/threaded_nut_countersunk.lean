import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.parts.threaded_nut_countersunk

-- The hexagon less what of the bore its thread's ridge leaves open, and less the two countersinks.
def solid (_ : Unit) : Res Net.Shape :=
  let k := (3.0 : Float).sqrt; let r1 := 3 - 5 * k / 16
  let ridge := threadRidge 1 r1 3 0 (fun r => 1/8 + (r - r1) / k) (-3) 17
  let corner := fun (i : Nat) => let a := Net.pi / 3 * i.real; pt (10 / k * a.cos) (10 / k * a.sin) 0
  let hex := Net.between ((Array.range 6).map corner) ((Array.range 6).map fun i => corner i + pt 0 0 5.2)
  let sink := fun (z s : Float) => let d := 3.24 / k; lathed #[(0, z - s * d), ((d + 0.5) * k, z + s * 0.5), (0, z + s * 0.5)]
  .ok (((hex \ (Net.rod (pt 0 0 (-0.7)) (pt 0 0 5.9) 3 \ ridge)) \ sink 5.2 1) \ sink 0 (-1))

end Bench.parts.threaded_nut_countersunk
