import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.grooved_drum_grown

def solid (_ : Unit) : Res Solid :=
(revolve [(0, 0), (10, 0), (10, 4.2), (7, 4.2), (7, 5.8), (10, 5.8), (10, 10), (0, 10)]).grown 1

end Bench.offset.grooved_drum_grown
