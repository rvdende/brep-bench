import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.cylinders_crossed_a_million_from_the_origin

def solid (_ : Unit) : Res Solid :=
  let c := vec 600000 (-800000) 0
  let bar := fun (a : P3) => Solid.cylinder (c - a.smul (ratio 10 7)) (c + a.smul (ratio 10 7)) 3
  .ok (bar (vec 2 3 6) ∩ bar (vec 3 (-6) 2))

end Bench.scale.cylinders_crossed_a_million_from_the_origin
