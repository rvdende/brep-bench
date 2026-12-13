import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.l_block_rounded_inside_grown_past_its_round

def solid (_ : Unit) : Res Solid :=
(extrudePath (0, 0) [.to (20, 0), .to (20, 5), .to (9, 5), .arc (9, 9) false (5, 9), .to (5, 15), .to (0, 15)] 0 8).grown 5

end Bench.offset.l_block_rounded_inside_grown_past_its_round
