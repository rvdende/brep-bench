import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_blind_bore_grown_past_its_fillet

def solid (_ : Unit) : Res Solid := do
(← revolvePath (0, 0) [.to (10, 0), .to (10, 8), .to (5, 8), .to (5, 4), .arc (3, 4) false (3, 2), .to (0, 2)]).grown 3

end Bench.offset.filleted_blind_bore_grown_past_its_fillet
