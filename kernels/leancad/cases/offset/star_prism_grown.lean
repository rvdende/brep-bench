import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.star_prism_grown

def solid (_ : Unit) : Res Solid :=
  -- (Its points are rounded as `degrees` says.)
  let at_ := fun (k : Nat) => let (c, s) := degrees (90 + 36 * k : Nat); let r : Surd := if k % 2 = 0 then 10 else 5; (r * c, r * s)
  (extrude ((List.range 10).map at_) 0 2).grown 0.5

end Bench.offset.star_prism_grown
