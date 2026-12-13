import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.box_top_asymmetric

def solid (_ : Unit) : Res Solid := (block o (vec 20 10 6)).bevelled (atHeight 6) (facing zAxis 6) (.two 1 2)

end Bench.chamfer.box_top_asymmetric
