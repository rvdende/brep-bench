import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.knife_edge_dish

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 \ ball (vec 0 0 10) 5)

end Bench.tangent.knife_edge_dish
