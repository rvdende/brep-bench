import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.shaft_v_groove_deleted

def solid (_ : Unit) : Res Solid :=
(revolve [(0, 0), (5, 0), (5, 8), (3, 10), (5, 12), (5, 20), (0, 20)]).edited (without cones)

end Bench.edit.shaft_v_groove_deleted
