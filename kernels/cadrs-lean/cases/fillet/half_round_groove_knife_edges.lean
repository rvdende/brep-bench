import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.half_round_groove_knife_edges

def solid (_ : Unit) : Res Solid := knifeGroove.filleted (atHeight 30) 3

end Bench.fillet.half_round_groove_knife_edges
