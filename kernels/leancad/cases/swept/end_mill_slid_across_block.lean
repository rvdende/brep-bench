import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.end_mill_slid_across_block

def solid (_ : Unit) : Res Solid :=
  do return block (vec 0 (-5) 0) (vec 20 5 10) \ (← carried (0, 0) (drum 2 8) (vec (-5) 0 7) [.to (vec 25 0 7)])

end Bench.swept.end_mill_slid_across_block
