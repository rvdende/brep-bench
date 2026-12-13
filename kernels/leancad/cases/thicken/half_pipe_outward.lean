import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.half_pipe_outward

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10 ∩ halfSpace (vec 0 (-1) 0) 0).wrapped 1 fun s => s.kind = "plane"

end Bench.thicken.half_pipe_outward
