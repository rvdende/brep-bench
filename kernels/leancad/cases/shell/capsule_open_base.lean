import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.capsule_open_base

def solid (_ : Unit) : Res Solid :=
  -- (A union's parts are each shelled whole: the inside is the same capsule 1 less round.)
  let capsule := fun (r : Surd) => drill 0 0 r 0 10 ∪ ball (vec 0 0 10) r
  .ok ((capsule 5 \ capsule 4) ∩ halfSpace (-zAxis) 0)

end Bench.shell.capsule_open_base
