import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.tube

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 6 0 10 \ drill 0 0 5 0 10)

end Bench.thicken.tube
