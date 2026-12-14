import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.parts.knurled_cap_threaded_inside

def solid (_ : Unit) : Res Net.Shape :=
  let k := (3.0 : Float).sqrt; let (r, R, s) := (13.85, 14.75, 15.05)
  -- (Its sheets meet where the skirt is bare, a quarter of the pitch on from a tooth.)
  let (c, s') := ((degF 1).cos, (degF 1).sin)
  let shell := Net.turned {} (Net.outline #[(0, 10.4), (r, 10.4), (r, 0), (R, 0), (R, 11.6), (0, 11.6)]) { x := pt c s' 0, y := pt (-s') c 0 }
  let at_ := fun (r a : Float) => pt (r * (degF (4 * a)).cos) (r * (degF (4 * a)).sin) 0
  -- (Each tooth's two sides run on a little into the skirt, and all of them are a ring that goes round within it.)
  let teeth := Net.prism { o := pt 0 0 1 } (Net.sides ((Array.range 90).flatMap fun (n : Nat) =>
    let (a, b, c, d) := (at_ R (n.real + 0.5), at_ s (n.real + 0.625), at_ s (n.real + 0.875), at_ R (n.real + 1))
    #[a - (b - a).smul 0.5, b, c, d + (d - c).smul 0.5]) ++ Net.round 14.3) 9.2
  -- (The ridge too, so that it crosses the bore.)
  let ridge := threadRidge 2.7 12.8 14.2 2 (fun q => 0.3375 + (q - 12.8) / k) (-3) 12
  let slab := lathed #[(12, 2), (14.4, 2), (14.4, 8.8), (12, 8.8)]
  .ok (shell ∪ teeth ∪ (ridge ∩ slab))

end Bench.parts.knurled_cap_threaded_inside
