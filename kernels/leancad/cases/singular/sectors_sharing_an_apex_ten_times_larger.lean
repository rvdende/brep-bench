import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.sectors_sharing_an_apex_ten_times_larger

def solid (_ : Unit) : Res Solid :=
  let cone := fun (a : P3) => prim [(.cone o a 1, false)] none
  .ok (ball o 100 ∩ cone zAxis ∩ cone (vec (root 3) 0 1))

end Bench.singular.sectors_sharing_an_apex_ten_times_larger
