import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.half_torus_open_ends

def solid (_ : Unit) : Res Solid := (ring o zAxis 6 2 ∩ halfSpace (vec 0 (-1) 0) 0).shell 0.5 fun s => s.kind = "plane"

end Bench.shell.half_torus_open_ends
