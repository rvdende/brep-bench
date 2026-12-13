import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.boolean.golf_ball

def solid (_ : Unit) : Res Net.Shape :=
  let g := (1 + (5.0 : Float).sqrt) / 2
  let l := #[-1.0, 1].flatMap fun a => #[-g, g].flatMap fun b => #[pt 0 a b, pt a b 0, pt b 0 a]
  let near := fun (i j : Nat) => i < j && ((l[i]! - l[j]!).len - 2).abs < 1e-9
  let r := Array.range 12
  let two := r.flatMap fun i => (r.filter (near i)).map fun j => l[i]! + l[j]!
  let three := r.flatMap fun i => (r.filter (near i)).flatMap fun j => (r.filter fun k => near i k && near j k).map fun k => l[i]! + l[j]! + l[k]!
  .ok ((l ++ two ++ three).foldl (fun s d => s \ Net.ball (d.unit.smul 10.6) 1.2) (Net.ball (pt 0 0 0) 10))

end Bench.boolean.golf_ball
