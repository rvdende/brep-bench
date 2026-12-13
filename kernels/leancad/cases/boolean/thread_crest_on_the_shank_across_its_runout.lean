import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.boolean.thread_crest_on_the_shank_across_its_runout

def solid (_ : Unit) : Res Net.Shape :=
  let pitch := 1.25; let k := (3.0 : Float).sqrt; let r1 := 4 - 5 * k * pitch / 16
  let half := fun (r : Float) => pitch / 16 + (4 - r) / k
  -- From a turn and more below to as much above, and cut square.
  let part := fun (i : Nat) (f : Float → Float → Float × Float) => (⟨fun u v =>
    let a := Net.pi * (i.real + u); let (r, z) := f u v
    pt (r * a.cos) (r * a.sin) (5 + pitch * a / (2 * Net.pi) + z), .spline⟩ : Skin)
  let turns := (Array.range 18).flatMap fun i => #[
    part i fun _ v => (4, half 4 * (2 * v - 1)),
    part i fun _ v => let r := r1 + (4 - r1) * v; (r, half r),
    part i fun _ v => let r := r1 + (4 - r1) * v; (r, -(half r)),
    part i fun _ v => (r1, half r1 * (2 * v - 1))]
  let ridge : Shape := ⟨turns, fun p =>
    let r := (p.x * p.x + p.y * p.y).sqrt
    let t := (p.z / pitch - Float.atan2 p.y p.x / (2 * Net.pi)); let t := (t - t.round).abs * pitch
    max (max (r1 - r) (r - 4)) ((t - half r) * 0.8), false⟩
  let span := Net.rod (pt 0 0 6.25) (pt 0 0 15.625) 5
  let shank := Net.turned (.along (pt 0 0 0) (pt 0 0 1)) (Net.outline #[(0, 0), (4, 0), (4, 7.5), (r1, 10.625), (r1, 18.125), (0, 18.125)])
  .ok (shank ∪ (ridge ∩ span))

end Bench.boolean.thread_crest_on_the_shank_across_its_runout
