import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.boxes_sharing_a_face

def solid (_ : Unit) : Res Solid := .ok (blockA ∪ block (vec 10 0 0) (vec 20 10 10))

end Bench.boolean.boxes_sharing_a_face
