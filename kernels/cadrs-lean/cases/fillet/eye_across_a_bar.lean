import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.eye_across_a_bar

def solid (_ : Unit) : Res Solid :=
  (block (vec (-40) (-8) (-5)) (vec 40 8 5) ∪ Solid.cylinder (vec 0 (-8) 0) (vec 0 8 0) 14).filleted
    (fun p => p.x * p.x = 171 && p.z * p.z = 25) 3

end Bench.fillet.eye_across_a_bar
