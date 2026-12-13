import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.loft.square_to_round_three_times_larger

def solid (_ : Unit) : Res Net.Shape := .ok (transition 3)

end Bench.loft.square_to_round_three_times_larger
