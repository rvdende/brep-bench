import cases.util
open LeanKernel Solid Bench

namespace Bench.draft.box_cross_drilled

def solid (_ : Unit) : Res Solid :=
(block o (vec 30 20 20) \ Solid.cylinder (vec (-10) 10 10) (vec 40 10 10) 4) |> lean (fun s => facing (vec 1 0 0) 30 s || facing (vec (-1) 0 0) 0 s) 0 8

end Bench.draft.box_cross_drilled
