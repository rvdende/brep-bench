import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.lens_rim_two_distances

def solid (_ : Unit) : Res Solid :=
  let upper := fun s => match s with | .sphere c _ => c.z.sign < 0 | _ => false
  (ball (vec 0 0 3) 5 ∩ ball (vec 0 0 (-3)) 5).bevelled (fun _ => true) upper (.two 2 1)

end Bench.chamfer.lens_rim_two_distances
