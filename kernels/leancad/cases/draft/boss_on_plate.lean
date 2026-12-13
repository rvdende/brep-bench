import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.boss_on_plate

def solid (_ : Unit) : Res Solid := (block (vec (-20) (-20) 0) (vec 20 20 5) ∪ drill 0 0 8 5 17) |> lean cylinders 5 4

end Bench.draft.boss_on_plate
