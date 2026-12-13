import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.blind_bore_floor_bevel_deleted

def solid (_ : Unit) : Res Solid :=
(cuts (block (vec (-10) (-10) 0) (vec 10 10 10)) [drill 0 0 4 5 11, frustum (vec 0 0 5) (vec 0 0 4) 4 3]).edited (without cones)

end Bench.edit.blind_bore_floor_bevel_deleted
