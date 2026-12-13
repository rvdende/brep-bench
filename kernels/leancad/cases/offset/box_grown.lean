import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.box_grown

def solid (_ : Unit) : Res Solid := bench10.grown 1

end Bench.offset.box_grown
