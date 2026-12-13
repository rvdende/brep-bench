import cases.util
open LeanKernel Solid Bench

namespace Bench.feature.post_up_to_dome

def solid (_ : Unit) : Res Solid :=
  let dome := drill 0 0 20 (-2) 0 ∪ ((ball o 20 \ ball o 18) ∩ halfSpace (-zAxis) 0)
  .ok (dome ∪ (drill 0 0 3 0 19 ∩ ball o 18))

end Bench.feature.post_up_to_dome
