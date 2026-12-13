import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.box_slid_along_its_face

def solid (_ : Unit) : Res Solid := .ok (slidHull (corners o (vec 10 6 4)) (vec 8 5 0))

end Bench.swept.box_slid_along_its_face
