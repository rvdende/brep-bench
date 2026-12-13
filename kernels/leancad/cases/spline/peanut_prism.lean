import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.peanut_prism

def solid (_ : Unit) : Res Net.Shape :=
  let l := Net.closedSpans 3 (#[(14, 0), (12, 8), (4, 6), (0, -21 / 8), (-4, 6), (-12, 8), (-14, 0), (-12, -8), (-4, -6), (0, 21 / 8), (4, -6), (12, -8)].map fun (x, y) => pt x y 0)
  -- (Its ends as strips across: each lower span faces the one above it.)
  let wall := fun (f : Path) => (⟨fun u v => f u + pt 0 0 (10 * v), .spline⟩ : Skin)
  let n := l.size
  let low := fun (k : Nat) (t : Float) => let p := (l[k]!) t; pt p.x (-p.y) 0
  let end_ := fun (z : Float) => (Array.range n).filterMap fun k =>
    -- A span whose mirror image is above y = 0.
    let m := (l[k]!) 0.5
    if m.y < 0 then some (⟨fun u v => (l[k]! u).mix (low k u) v + pt 0 0 z, .plane (pt 0 0 z) (pt 0 0 1)⟩ : Skin) else none
  .ok ⟨l.map wall ++ end_ 0 ++ end_ 10, fun _ => 1, true⟩

end Bench.spline.peanut_prism
