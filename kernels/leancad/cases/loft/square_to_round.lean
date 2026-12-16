import cases.util
open LeanKernel Solid Bench

namespace Bench.loft.square_to_round

def solid (_ : Unit) : Res Solid := .ok (squareToRound 1)

end Bench.loft.square_to_round
