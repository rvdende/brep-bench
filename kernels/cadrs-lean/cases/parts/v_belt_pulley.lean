import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.v_belt_pulley

def solid (_ : Unit) : Res Solid :=
.ok (cuts (drill 0 0 12 (-14) 14 ∪ drill 0 0 28 (-9) 9) [drill 0 0 6 (-15) 15, revolve [(22, 0), (29, -5), (29, 5)]])

end Bench.parts.v_belt_pulley
