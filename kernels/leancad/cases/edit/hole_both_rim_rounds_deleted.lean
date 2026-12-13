import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.hole_both_rim_rounds_deleted

def solid (_ : Unit) : Res Solid := do
(← (block o (vec 20 10 10) \ drill 10 5 2 (-1) 11).filleted (fun p => onHole p) 1).edited (without tori)

end Bench.edit.hole_both_rim_rounds_deleted
