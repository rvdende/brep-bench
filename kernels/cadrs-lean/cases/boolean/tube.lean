import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.tube

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 \ drill 0 0 3 (-1) 11)

end Bench.boolean.tube
