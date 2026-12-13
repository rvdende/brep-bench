import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.boss_root_round_deleted

def solid (_ : Unit) : Res Solid := do
(← turnedRound [((0, -4), 0), ((8, -4), 0), ((8, 0), 0), ((3, 0), 1), ((3, 8), 0), ((0, 8), 0)]).edited (without tori)

end Bench.edit.boss_root_round_deleted
