import cases.util
open LeanKernel Solid Bench

namespace Bench.feature.rib_revolved_to_a_stop

def solid (_ : Unit) : Res Solid :=
  let hub := drill 0 0 10 0 10
  let (c, s) := degrees 120
  let (c', s') := degrees 135
  let from_ := fun (c s : Surd) => halfSpace (vec s (-c) 0) 0
  let to := fun (c s : Surd) => halfSpace (vec (-s) c 0) 0
  let rib := revolve [(5, 0), (20, 0), (20, 4), (5, 4)] ∩ from_ 1 0 ∩ to c s
  .ok (hub ∪ (drill 0 0 25 0 10 ∩ from_ c s ∩ to c' s') ∪ rib)

end Bench.feature.rib_revolved_to_a_stop
