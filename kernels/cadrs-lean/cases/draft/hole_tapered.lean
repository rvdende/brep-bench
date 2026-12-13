import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.hole_tapered

def solid (_ : Unit) : Res Solid := (block (vec (-15) (-15) 0) (vec 15 15 20) \ drill 0 0 6 0 20) |> lean cylinders 0 3

end Bench.draft.hole_tapered
