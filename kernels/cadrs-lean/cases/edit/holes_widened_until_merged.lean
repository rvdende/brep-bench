import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.holes_widened_until_merged

def solid (_ : Unit) : Res Solid :=
(cuts (block o (vec 40 30 8)) [drill 15 15 3 (-1) 9, drill 25 15 3 (-1) 9]).edited (widening 3)

end Bench.edit.holes_widened_until_merged
