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
  let pitch := degF 4
  let at_ := fun (r a : Float) => pt (r * (a * pitch).cos) (r * (a * pitch).sin) 1
  -- (Each tooth's two sides run on a little into the skirt.)
  let sides := fun (n : Float) =>
    let (a, b, c, d) := (at_ R (n + 0.5), at_ s (n + 0.625), at_ s (n + 0.875), at_ R (n + 1))
    #[(a - (b - a).smul 0.5, b), (b, c), (c, d + (d - c).smul 0.5)]
  let up := pt 0 0 9.2
  let wall := fun ((a, b) : Pt × Pt) => Net.ruled (Net.line a b) (Net.line (a + up) (b + up)) (.plane a ((b - a).cross up).unit)
  let level := fun (z : Float) => #[Net.flat (pt 0.0123 0.0217 z) (pt 15.5 0 0) (pt 0 15.5 0)]
  let planes := (sides 0).map fun (a, b) => (a, ((b - a).cross up).unit)
  let teeth : Shape := ⟨(Array.range 90).flatMap (fun n => (sides n.real).map wall) ++ level 1 ++ level 10.2, fun p =>
    let q := (p.x * p.x + p.y * p.y).sqrt
    let a := Float.atan2 p.y p.x / pitch; let a := (a - a.floor) * pitch
    let p' := pt (q * a.cos) (q * a.sin) 1
    planes.foldl (fun m (o, n) => max m ((p' - o).dot n)) (max (14.5 - q) (max (1 - p.z) (p.z - 10.2))), false⟩
  -- (The ridge too, so that it crosses the bore.)
  let ridge := threadRidge 2.7 12.8 14.2 2 (fun q => 0.3375 + (q - 12.8) / k) (-3) 12
  let slab := lathed #[(12, 2), (14.4, 2), (14.4, 8.8), (12, 8.8)]
  .ok (shell ∪ teeth ∪ (ridge ∩ slab))

end Bench.parts.knurled_cap_threaded_inside
