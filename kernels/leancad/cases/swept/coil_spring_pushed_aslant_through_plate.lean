import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.coil_spring_pushed_aslant_through_plate

-- A ball slid along a line draws a tube about it: so the spring's is what is within 0.4 of the lines through its helix.
def solid (_ : Unit) : Res Net.Shape :=
  let d := (pt 3 1 18).unit; let r := 0.4
  let coil : Path := fun a => pt (2 * a.cos) (2 * a.sin) (-12 + 1.5 * a / (2 * Net.pi))
  let way := fun (a : Float) => (pt (-2 * a.sin) (2 * a.cos) (1.5 / (2 * Net.pi))).cross d |>.unit
  let at_ := fun (p : Pt) (z : Float) => p + d.smul ((z - p.z) / d.z)
  let walls := (Array.range 12).flatMap fun i => #[r, -r].map fun s => (⟨fun u v =>
    let a := Net.pi / 2 * (i.real + u); at_ (coil a + (way a).smul s) (-1 + 6 * v), .spline⟩ : Skin)
  let ends := #[0.0, 6 * Net.pi].flatMap fun a => (Net.rod (at_ (coil a) (-1)) (at_ (coil a) 5) r).skins.extract 2 4
  let hole : Shape := ⟨walls ++ ends, fun p => leastOf (fun t => ((p - coil (6 * Net.pi * t)).cross d).len) 96 - r, false⟩
  .ok (Net.box (pt (-15) (-15) 0) (pt 15 15 4) \ hole)

end Bench.swept.coil_spring_pushed_aslant_through_plate
