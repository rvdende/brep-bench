import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.rounded_frustum_hollowed_past_its_rounds

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 1.5 1.5).hollowed 2 fun _ => false

end Bench.shell.rounded_frustum_hollowed_past_its_rounds
