import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.coaxial_overlap

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 ∪ drill 0 0 5 6 16)

end Bench.tangent.coaxial_overlap
