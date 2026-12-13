import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.frustum_bottom_rounded_shelled_open_past_its_round

def solid (_ : Unit) : Res Solid := do (← roundedFrustum 1.5 0).hollowed 2 top

end Bench.shell.frustum_bottom_rounded_shelled_open_past_its_round
