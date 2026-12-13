import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.creased_bar_turned_through_ring_sector

def solid (_ : Unit) : Res Net.Shape :=
  let f : Frame := ⟨pt 0 0 0, pt 1 0 0, pt 0 (degF 20).cos (-(degF 20).sin), pt 0 (degF 20).sin (degF 20).cos⟩
  let k := (degF 2).tan
  let at_ := fun (h : Float) => let d := h.abs * k
    #[(10 + d, -2 + d), (13 - d, -2 + d), (13 - d, 2 - d), (10 + d, 2 - d)].map fun (a, b) => f.at_ a b h
  let l := at_ (-4); let m := at_ 0; let h := at_ 4
  let walls := fun (a b : Array Pt) => (Array.range 4).map fun i => let j := (i + 1) % 4; #[a[i]!, a[j]!, b[j]!, b[i]!]
  .ok (ringPart 1 0 60 \ milled 0 140 (Net.convex (#[l, h] ++ walls l m ++ walls m h)))

end Bench.swept.creased_bar_turned_through_ring_sector
