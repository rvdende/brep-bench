import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.rounded_box_top_rim_chain_deleted

def solid (_ : Unit) : Res Solid := do
  -- The solid whose rim is rounded is every point within 1 of one 1 smaller, cut off at its foot.
  let core := ← drawnRound [((1, 1), 2), ((19, 1), 2), ((19, 11), 2), ((1, 11), 2)] (-5) 7
  let level := fun s => match s with | .cyl _ a _ => a.z.isZero | .torus .. => true | _ => false
  ((← core.grown 1) ∩ halfSpace (-zAxis) 0).edited (without level)

end Bench.edit.rounded_box_top_rim_chain_deleted
