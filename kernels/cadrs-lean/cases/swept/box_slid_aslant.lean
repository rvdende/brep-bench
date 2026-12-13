import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.box_slid_aslant

def solid (_ : Unit) : Res Solid := .ok (slidHull (corners o (vec 10 6 4)) (vec 8 5 3))

end Bench.swept.box_slid_aslant
