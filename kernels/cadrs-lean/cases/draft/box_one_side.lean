import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.box_one_side

def solid (_ : Unit) : Res Solid := block o (vec 20 12 10) |> lean (facing (vec 1 0 0) 20) 0 10

end Bench.draft.box_one_side
