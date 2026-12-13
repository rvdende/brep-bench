import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.boxes_sharing_part_of_a_face

def solid (_ : Unit) : Res Solid := .ok (blockA ∪ block (vec 5 0 10) (vec 15 10 20))

end Bench.boolean.boxes_sharing_part_of_a_face
