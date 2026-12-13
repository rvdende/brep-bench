import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.saddle_drum

def solid (_ : Unit) : Res Solid := .ok (saddleDrum)

end Bench.geometry.saddle_drum
