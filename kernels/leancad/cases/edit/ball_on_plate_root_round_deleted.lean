import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.ball_on_plate_root_round_deleted

def solid (_ : Unit) : Res Solid := do (← ballOnPlate 1).edited (without tori)

end Bench.edit.ball_on_plate_root_round_deleted
