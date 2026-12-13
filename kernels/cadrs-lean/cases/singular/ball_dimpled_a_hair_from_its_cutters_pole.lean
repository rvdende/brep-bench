import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.ball_dimpled_a_hair_from_its_cutters_pole

def solid (_ : Unit) : Res Solid :=
  -- The dimple's centre is 10.4 out, 120° round and 5.501 up.
  let rho := sqrt (10.4 * 10.4 - 5.501 * 5.501)
  let (c, s) := degrees 120
  .ok (ball o 10 \ ball (vec (rho * c) (rho * s) 5.501) 0.8)

end Bench.singular.ball_dimpled_a_hair_from_its_cutters_pole
