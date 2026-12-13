import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_ball_on_plate_grown_twice_its_fillet

def solid (_ : Unit) : Res Solid := do (← ballOnPlate 1.5).grown 3

end Bench.offset.filleted_ball_on_plate_grown_twice_its_fillet
