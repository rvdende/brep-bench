import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.bull_nose_profile

-- The two laps over the deepest are within its groove.
def solid (_ : Unit) : Res Net.Shape :=
  let d := (2500 - 1200 * (3 : Float).sqrt).sqrt
  let about := fun (r a : Float) => pt (60 + r * (degF a).cos) (60 + r * (degF a).sin) 0
  let toward := fun (a b : Pt) => Float.atan2 (b.y - a.y) (b.x - a.x) * 180 / Net.pi
  let past := fun (x a : Float) => a - 360 * ((a - x) / 360).floor
  -- Each lobe and the valley after it: middle, radius, and from one angle to another.
  let arcs := (Array.range 6).flatMap fun k =>
    let l := about 30 (60 * k.real); let v := about 40 (30 + 60 * k.real); let w := about 40 (60 * k.real - 30); let m := about 30 (60 * k.real + 60)
    let a := toward l w; let e := toward v m
    #[(l, 12.0, a, past a (toward l v)), (v, d - 12, e, past e (toward v l))]
  let up := pt 0 0 1
  let groove := arcs.flatMap fun (c, r, a, b) =>
    let at_ := fun (r z u : Float) => let t := degF (a + (b - a) * u); pt (c.x + r * t.cos) (c.y + r * t.sin) z
    #[(1.0 : Float), -1].flatMap (fun s => #[
      (⟨fun u v => at_ (r + 4 * s) (-8.5 + 9.5 * v) u, .cyl c up (r + 4 * s)⟩ : Skin),
      ⟨fun u v => let t := Net.pi / 2 * v; at_ (r + s * (2.5 + 1.5 * t.sin)) (-8.5 - 1.5 * t.cos) u, .ring (pt c.x c.y (-8.5)) up (r + 2.5 * s) 1.5⟩]) ++
    #[⟨fun u v => at_ (r - 2.5 + 5 * v) (-10) u, .plane (pt 0 0 (-10)) up⟩]
  let far := fun (p : Pt) => arcs.foldl (init := 1e300) fun m (c, r, a, b) =>
    let w := pt (p.x - c.x) (p.y - c.y) 0
    let t := past a (Float.atan2 w.y w.x * 180 / Net.pi)
    let to := fun (a : Float) => (w - pt (r * (degF a).cos) (r * (degF a).sin) 0).len
    min m (if t ≤ b then (w.len - r).abs else min (to a) (to b))
  let tool : Shape := ⟨groove, fun p =>
    let h := p.z + 10; let q := far p
    if h ≥ 1.5 then q - 4 else if q ≤ 2.5 then -h else ((q - 2.5) * (q - 2.5) + (h - 1.5) * (h - 1.5)).sqrt - 1.5, false⟩
  .ok (Net.box (pt 0 0 (-16)) (pt 120 120 0) \ tool)

end Bench.cnc.bull_nose_profile
