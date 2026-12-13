import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.windowed_plate_grown_past_its_corners

def solid (_ : Unit) : Res Solid := do (block (vec (-20) (-15) 0) (vec 20 15 4) \ (← window (-1) 5)).grown 3

end Bench.offset.windowed_plate_grown_past_its_corners
