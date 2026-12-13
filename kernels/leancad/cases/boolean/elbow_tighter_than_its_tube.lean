import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.boolean.elbow_tighter_than_its_tube

def solid (_ : Unit) : Res Net.Shape :=
  let f : Frame := ⟨pt 0 0 0, pt 0 0 1, pt 1 0 0, pt 0 1 0⟩
  -- The disk turned: its part beyond the axis passes through the quarter across from it.
  let a := Float.acos (-0.9)
  let wall := fun (t0 t1 from_ : Float) => (⟨fun u v =>
    let t := t0 + (t1 - t0) * v; let s := Net.pi / 2 * u + from_; let r := (18 + 20 * t.cos).abs
    f.at_ (r * s.cos) (r * s.sin) (20 * t.sin), .spline⟩ : Skin)
  let disk := fun (d : Pt) => Net.flat (d.smul 18) (d.smul 21) (pt 0 21 0)
  let turn : Shape := ⟨#[wall (-a) 0 0, wall 0 a 0, wall a (2 * Net.pi - a) Net.pi, disk (pt 0 0 1), disk (pt 1 0 0)], fun p =>
    let q := f.back p; let r := (q.x * q.x + q.y * q.y).sqrt
    let here := max (((r - 18) * (r - 18) + q.z * q.z).sqrt - 20) (max (-q.x) (-q.y))
    let over := max (((r + 18) * (r + 18) + q.z * q.z).sqrt - 20) (max q.x q.y)
    min here over, false⟩
  .ok (turn ∪ Net.rod (pt (-40) 0 18) (pt 0 0 18) 20 ∪ Net.rod (pt 18 0 (-40)) (pt 18 0 0) 20)

end Bench.boolean.elbow_tighter_than_its_tube
