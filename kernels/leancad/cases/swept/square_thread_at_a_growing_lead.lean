import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_thread_at_a_growing_lead

def solid (_ : Unit) : Res Net.Shape :=
  let m : Net.Motion := ⟨fun t p => let s := (-90 + 1350 * t) / 360; Net.Motion.turn (pt 0 0 0) (pt 0 0 1) (2 * pi * s) p + pt 0 0 (6 * s + 0.3 * s * s),
    fun t p => let s := (-90 + 1350 * t) / 360; Net.Motion.turn (pt 0 0 0) (pt 0 0 1) (-2 * pi * s) (p - pt 0 0 (6 * s + 0.3 * s * s))⟩
  .ok (Net.rod (pt 0 0 0) (pt 0 0 20) 5 \ m.drawn (Net.box (pt 4 (-8) (-1)) (pt 12 8 1)) #[] 10 true)

end Bench.swept.square_thread_at_a_growing_lead
