import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.rounded_hemisphere_hollowed_past_its_round

def solid (_ : Unit) : Res Solid := do (← roundedHemisphere).hollowed 2 fun _ => false

end Bench.shell.rounded_hemisphere_hollowed_past_its_round
