import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.chain_of_three_balls_halved

def solid (_ : Unit) : Res Solid := .ok (chainOfThreeBalls ∩ halfSpace (vec 0 0 (-1)) 0)

end Bench.boolean.chain_of_three_balls_halved
