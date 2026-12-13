import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.saddle_drum_bored

def solid (_ : Unit) : Res Solid := .ok (saddleDrum \ drill 0 0 3 (-1) 15)

end Bench.geometry.saddle_drum_bored
