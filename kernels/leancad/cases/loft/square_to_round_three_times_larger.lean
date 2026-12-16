import cases.util
open LeanKernel Solid Bench

namespace Bench.loft.square_to_round_three_times_larger

def solid (_ : Unit) : Res Solid := .ok (squareToRound 3)

end Bench.loft.square_to_round_three_times_larger
