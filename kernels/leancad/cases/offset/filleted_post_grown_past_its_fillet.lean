import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_post_grown_past_its_fillet

def solid (_ : Unit) : Res Solid := do
(← revolvePath (0, -4) [.to (8, -4), .to (8, 0), .to (5, 0), .arc (5, 2) false (3, 2), .to (3, 8), .to (0, 8)]).grown 3

end Bench.offset.filleted_post_grown_past_its_fillet
