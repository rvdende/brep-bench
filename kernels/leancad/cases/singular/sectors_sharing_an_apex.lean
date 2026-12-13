import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.sectors_sharing_an_apex

def solid (_ : Unit) : Res Solid :=
  let cone := fun (a : P3) => prim [(.cone o a 1, false)] none
  .ok (ball o 10 ∩ cone zAxis ∩ cone (vec (root 3) 0 1))

end Bench.singular.sectors_sharing_an_apex
