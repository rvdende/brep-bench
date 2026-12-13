import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.box_four_sides

def solid (_ : Unit) : Res Solid := block o (vec 20 12 10) |> lean upright 0 5

end Bench.draft.box_four_sides
