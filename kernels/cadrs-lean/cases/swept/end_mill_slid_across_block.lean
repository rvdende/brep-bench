import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.end_mill_slid_across_block

def solid (_ : Unit) : Res Solid :=
.ok (cuts (block (vec 0 (-5) 0) (vec 20 5 10)) [block (vec (-5) (-2) 7) (vec 25 2 15), drill (-5) 0 2 7 15, drill 25 0 2 7 15])

end Bench.swept.end_mill_slid_across_block
