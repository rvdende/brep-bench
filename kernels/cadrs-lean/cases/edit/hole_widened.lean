import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.hole_widened

def solid (_ : Unit) : Res Solid := (block o (vec 40 30 8) \ drill 20 15 5 (-1) 9).edited (widening 2)

end Bench.edit.hole_widened
