import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.flanged_drum_shrunk

def solid (_ : Unit) : Res Solid :=
(revolve [(0, 0), (8, 0), (8, 2.2), (11, 2.2), (11, 3.8), (8, 3.8), (8, 6), (0, 6)]).shrunk 1

end Bench.offset.flanged_drum_shrunk
