import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.boxes_common

def solid (_ : Unit) : Res Solid := .ok (blockA ∩ blockB)

end Bench.boolean.boxes_common
