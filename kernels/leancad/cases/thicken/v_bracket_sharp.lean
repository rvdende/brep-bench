import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.v_bracket_sharp

def solid (_ : Unit) : Res Solid := do
  -- Over the floor and under the wall, as far as each goes: 10 from the crease.
  let up := vec (-root 3) 0 1
  let ends := halfSpace (vec 1 0 0) 10 ∩ halfSpace (vec 1 0 (root 3)) 20 ∩ halfSpace (vec 0 (-1) 0) 0 ∩ halfSpace (vec 0 1 0) 8
  Sheet.thickened ⟨halfSpace (-zAxis) 0 ∩ halfSpace up 0, ends⟩ 1 0 (sharp := true)

end Bench.thicken.v_bracket_sharp
