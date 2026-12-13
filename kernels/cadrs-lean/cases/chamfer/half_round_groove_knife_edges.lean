import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.half_round_groove_knife_edges

def solid (_ : Unit) : Res Solid := knifeGroove.bevelled (atHeight 30) planes (.two 3 3)

end Bench.chamfer.half_round_groove_knife_edges
