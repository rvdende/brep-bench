import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_cone_boss_grown_past_its_fillet

def solid (_ : Unit) : Res Solid := do (← coneBoss 1).grown 2

end Bench.offset.filleted_cone_boss_grown_past_its_fillet
