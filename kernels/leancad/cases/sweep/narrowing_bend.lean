import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.narrowing_bend

def solid (_ : Unit) : Res Net.Shape :=
  let wall := fun (d : Float) (i : Nat) (t : Float) =>
    let h := 9 - 3 * t - d; let a := Net.pi / 2 * t
    let (x, z) := #[(h, h), (-h, h), (-h, -h), (h, -h)][i % 4]!
    pt ((30 + x) * a.cos) ((30 + x) * a.sin) z
  let walls := fun (d : Float) => (Array.range 4).map fun i => Net.ruled (wall d i) (wall d (i + 1))
  let ends := #[(0.0, pt 0 1 0), (1.0, pt 1 0 0)].flatMap fun (t, n) => (Array.range 4).map fun i =>
    (⟨fun u v => ((wall 0 i t).mix (wall 0 (i + 1) t) u).mix ((wall 2 i t).mix (wall 2 (i + 1) t) u) v, .plane (wall 0 0 t) n⟩ : Skin)
  .ok ⟨walls 0 ++ walls 2 ++ ends, fun _ => 1, true⟩

end Bench.sweep.narrowing_bend
