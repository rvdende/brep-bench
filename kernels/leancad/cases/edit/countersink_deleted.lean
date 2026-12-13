import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.countersink_deleted

def solid (_ : Unit) : Res Solid :=
(cuts (block o (vec 20 10 10)) [drill 10 5 2 (-1) 11, frustum (vec 10 5 10) (vec 10 5 8) 4 2]).edited (without cones)

end Bench.edit.countersink_deleted
