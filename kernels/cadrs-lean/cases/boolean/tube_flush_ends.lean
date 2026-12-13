import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.tube_flush_ends

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 \ drill 0 0 3 0 10)

end Bench.boolean.tube_flush_ends
