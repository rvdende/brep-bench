import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.parts.star_handle

def solid (_ : Unit) : Res Net.Shape :=
  -- A side's way out square to it: the tip's circle 4 under it, the fillet's 3 over it.
  let a := 33.1; let c := 15.9 * (0.5 : Float).sqrt
  let turn := Float.atan2 (-c) (a - c) ; let D := ((a - c) * (a - c) + c * c).sqrt
  let n := turn + Net.pi - (7 / D).acos
  let section_ := fun (d : Float) => (Array.range 4).flatMap fun q =>
    let t := degF (90 * q.real); let o := t * 180 / Net.pi; let w := n * 180 / Net.pi
    let tip := pt (a * t.cos) (a * t.sin) 0; let fillet := pt (c * (t.cos - t.sin)) (c * (t.cos + t.sin)) 0
    let arm := arcOf tip (4 - d) (o - w) (o + w)
    let bay := arcOf fillet (3 + d) (o + w + 180) (o + 270 - w)
    let next := pt (a * -t.sin) (a * t.cos) 0
    #[arm, Net.line (arm 1) (bay 0), bay, Net.line (bay 1) (arcOf next (4 - d) (o + 90 - w) (o + 90 + w) 0)]
  .ok (inFrame (sideways 12) (stacked #[section_ (12 * (degF 2).tan), (section_ 0).map (atZ 12)]))

end Bench.parts.star_handle
