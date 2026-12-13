import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.rounded_hemisphere_shrunk_past_its_round

def solid (_ : Unit) : Res Solid := do (← roundedHemisphere).shrunk 1.5

end Bench.offset.rounded_hemisphere_shrunk_past_its_round
