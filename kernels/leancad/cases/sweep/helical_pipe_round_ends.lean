import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.helical_pipe_round_ends

def solid (_ : Unit) : Res Net.Shape := .ok ((Net.Motion.riding fun t => helix 10 5 (6 * Net.pi * t)).pipe (pt 0 0 0) 1 6)

end Bench.sweep.helical_pipe_round_ends
