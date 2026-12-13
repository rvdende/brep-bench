import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.spheroid_wheel_screwed_through_rod

def solid (_ : Unit) : Res Net.Shape :=
  let h := (2 * pi * 4.75 / 30).atan
  let f := Frame.along (pt 10.5 0 0) (pt 0 h.cos (-h.sin))
  let skins := #[0.0, 1.0].flatMap fun s => #[0.0, 1.0].map fun e => (⟨fun u v =>
    let a := pi * (u + s); let b := pi / 2 * (v + e - 1); f.at_ (6 * b.cos * a.cos) (6 * b.cos * a.sin) (1.5 * b.sin), .spline⟩ : Skin)
  .ok (threaded 30 (-90) 330 ⟨skins, fun p => let q := f.back p; ((q.x * q.x + q.y * q.y) / 36 + q.z * q.z / 2.25).sqrt - 1, false⟩)

end Bench.swept.spheroid_wheel_screwed_through_rod
