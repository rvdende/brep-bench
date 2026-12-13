import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.filleted_cone_boss_grown_twice_its_fillet

def solid (_ : Unit) : Res Solid := do (← coneBoss 1.5).grown 3

end Bench.offset.filleted_cone_boss_grown_twice_its_fillet
