import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.blind_bore_floor_round_deleted

def solid (_ : Unit) : Res Solid := do
(block (vec (-10) (-10) 0) (vec 10 10 10) \ (← turnedRound [((0, 4), 0), ((4, 4), 1), ((4, 11), 0), ((0, 11), 0)])).edited (without tori)

end Bench.edit.blind_bore_floor_round_deleted
