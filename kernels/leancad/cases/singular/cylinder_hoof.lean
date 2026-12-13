import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.cylinder_hoof

def solid (_ : Unit) : Res Solid :=
  let (c, s) := degrees 30
  .ok (drill 0 0 5 (-1) 10 ∩ halfSpace (vec 0 0 (-1)) 0 ∩ halfSpace (vec (-s) 0 c) 0)

end Bench.singular.cylinder_hoof
