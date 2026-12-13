import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.thicken.parabolic_trough

def solid (_ : Unit) : Res Net.Shape :=
  let low := fun (t : Float) => let x := 8 * t - 4; pt x (x * x / 8) 0
  let high := fun (t : Float) => let p := low t; p + (pt (-p.x / 4) 1 0).unit
  -- (Its strip, drawn along y.)
  let wall := fun (f : Path) => (⟨fun u v => let p := f u; pt p.x (10 * v) p.y, .spline⟩ : Skin)
  let end_ := fun (y : Float) => (Net.ruled (fun t => let p := low t; pt p.x y p.y) (fun t => let p := high t; pt p.x y p.y) (.plane (pt 0 y 0) (pt 0 1 0)) : Skin)
  .ok ⟨#[wall low, wall high, wall (Net.line (low 0) (high 0)), wall (Net.line (low 1) (high 1)), end_ 0, end_ 10], fun _ => 1, true⟩

end Bench.thicken.parabolic_trough
