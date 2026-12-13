import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.swept.ring_slid_flat_short_of_its_hole

def solid (_ : Unit) : Res Net.Shape :=
  let ring := fun (x : Float) => (Array.range 4).flatMap fun k =>
    let a := k.real * pi / 2; (Net.Turned.arc (6, 0) 2 a (a + pi / 2)).skins { o := pt x 0 0, x := pt 0 1 0, y := pt (-1) 0 0 }
  -- The bars its sides at y = 6 and -6 draw, and the flats its top and bottom circles draw.
  let bar := fun (s : Float) => (Array.range 4).map fun k =>
    (⟨fun u v => let a := (k.real + u) * pi / 2; pt (6 * v) (s * 6 + 2 * a.cos) (2 * a.sin), .cyl (pt 0 (s * 6) 0) (pt 1 0 0) 2⟩ : Skin)
  let level := fun (z : Float) => Net.flat (pt 3 0 z) (pt 12 0 0) (pt 0 9 0)
  let off := fun (x : Float) (p : Pt) => let r := ((p.x - x) * (p.x - x) + p.y * p.y).sqrt - 6; (r * r + p.z * p.z).sqrt - 2
  -- In it where the ring is at some moment.
  .ok ⟨ring 0 ++ ring 6 ++ bar 1 ++ bar (-1) ++ #[level 2, level (-2)], fun p => leastOf (fun t => off (6 * t) p), false⟩

end Bench.swept.ring_slid_flat_short_of_its_hole
