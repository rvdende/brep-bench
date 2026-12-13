import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.coil_united_with_a_leaning_rod

def solid (_ : Unit) : Res Net.Shape :=
  let r := 7.0
  let wall := (Array.range 4).flatMap fun k => (Array.range 2).map fun h => (⟨fun u v =>
    let t := pi * (k.real + v); let a := pi * (h.real + u); let x := r + 0.5 * a.cos
    pt (x * t.cos) (x * t.sin) (0.75 + 2.5 * t / (2 * pi) + 0.5 * a.sin), .spline⟩ : Skin)
  let end_ := fun (z : Float) => Net.lid (pt r 0 z) ((Net.round 0.5).map fun f t => let p := f t; pt (r + p.x) 0 (z + p.y))
  let a := pt 2.5 (-6.5) 0.5; let d := (pt (-1) 2.5 1).unit
  let coil : Shape := ⟨wall ++ end_ 0.75 ++ end_ 5.75, fun p =>
    let a := Float.atan2 p.y p.x; let a := if a < 0 then a + 2 * pi else a
    let x := (p.x * p.x + p.y * p.y).sqrt - r
    let at_ := fun (a : Float) => let z := p.z - 0.75 - 2.5 * a / (2 * pi); (x * x + z * z).sqrt - 0.5
    min (at_ a) (at_ (a + 2 * pi)), false⟩
  .ok (coil ∪ Net.rod a (a + d.smul 15) 2)

end Bench.sweep.coil_united_with_a_leaning_rod
