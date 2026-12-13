import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.half_pipe_inward

def solid (_ : Unit) : Res Solid := .ok ((drill 0 0 5 0 10 \ drill 0 0 3 0 10) ∩ halfSpace (vec 0 (-1) 0) 0)

end Bench.thicken.half_pipe_inward
