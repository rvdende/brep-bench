import cases.util
import LeanKernel.Follow
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.flat_end_mill_profile

def solid (_ : Unit) : Res Net.Shape :=
  let up := pt 0 0 1
  let cross := (#[(45, 10), (75, 10), (75, 30), (100, 30), (100, 60), (75, 60), (75, 80), (45, 80), (45, 60), (20, 60),
    (20, 30), (45, 30)] : Array (Float × Float))
  let lap := fun (z : Float) =>
    let corner := fun (i : Nat) => let (x, y) := cross[i % 12]!; pt x y z
    -- Along each side to where its corner's arc begins, and round that.
    let sides := (Array.range 12).flatMap fun i =>
      let b := corner (i + 1); let u := (b - corner i).unit; let w := (corner (i + 2) - b).unit
      let a := b - u.smul 6
      (#[.to a, .round (a + w.smul 6) up ((u.cross w).z * pi / 2)] : Array Net.Go)
    ((#[.to (pt 60 10 z)] : Array Net.Go) ++ sides).push (.to (pt 60 10 z))
  let path := Net.course (pt 60 10 5) (((#[-3, -6, -9] : Array Float).flatMap lap).push (.to (pt 60 10 5)))
  let plate := Net.box (pt 0 0 (-15)) (pt 120 90 0)
  .ok (plate \ (Net.rod (pt 0 0 0) (pt 0 0 20) 3).along path plate.skins)

end Bench.cnc.flat_end_mill_profile
