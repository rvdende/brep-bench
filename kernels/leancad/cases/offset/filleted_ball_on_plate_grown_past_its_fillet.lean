import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_ball_on_plate_grown_past_its_fillet

def solid (_ : Unit) : Res Solid := do (← ballOnPlate 1).grown 2

end Bench.offset.filleted_ball_on_plate_grown_past_its_fillet
