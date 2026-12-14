import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.lobed_plate_rims

def solid (_ : Unit) : Res Solid :=
  -- The outline: the star through the lobes' and the hollows' centres by turns, with the lobes, less the hollows.
  let d := 20 * root 3 + 6 * root 29
  let at_ := fun (k : Nat) => let (c, s) := degrees ((30 * k : Nat) : Rat); let r : Surd := if k % 2 = 0 then 40 else d; ((r * c, r * s) : P2)
  let pins := fun (ks : List Nat) (r lo hi : Surd) => ks.map fun k => let (x, y) := at_ k; drill x y r lo hi
  let star := extrude ((List.range 12).map at_) 0 12
  let plate := unions (cuts star (pins [1, 3, 5, 7, 9, 11] 30 (-1) 13) :: pins [0, 2, 4, 6, 8, 10] 8 0 12)
  plate.filleted (fun p => p.z = 0 || p.z = 12) 1

end Bench.fillet.lobed_plate_rims
