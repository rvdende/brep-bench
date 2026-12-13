import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.flat_cone_foot_round_deleted

def solid (_ : Unit) : Res Solid := do (← turnedRound [((0, 0), 0), ((6.5, 0), 0.15), ((0, 3.5), 0)]).edited (without tori)

end Bench.edit.flat_cone_foot_round_deleted
