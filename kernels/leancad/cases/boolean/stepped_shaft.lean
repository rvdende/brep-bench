import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.stepped_shaft

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 ∪ drill 0 0 3 10 20)

end Bench.boolean.stepped_shaft
