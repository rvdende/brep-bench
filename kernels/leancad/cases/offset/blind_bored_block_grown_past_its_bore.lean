import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.blind_bored_block_grown_past_its_bore

def solid (_ : Unit) : Res Solid := (block (vec (-10) (-10) 0) (vec 10 10 10) \ drill 0 0 3 2 11).grown 4

end Bench.offset.blind_bored_block_grown_past_its_bore
