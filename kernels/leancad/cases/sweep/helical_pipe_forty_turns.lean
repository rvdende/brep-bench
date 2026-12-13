import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.helical_pipe_forty_turns

def solid (_ : Unit) : Res Net.Shape := .ok (Net.carried (parts 80 fun t => helix 10 5 (80 * Net.pi * t)) (Net.round 1))

end Bench.sweep.helical_pipe_forty_turns
