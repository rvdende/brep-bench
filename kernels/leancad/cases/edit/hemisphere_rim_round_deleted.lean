import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.hemisphere_rim_round_deleted

def solid (_ : Unit) : Res Solid := do (← roundedHemisphere).edited (without tori)

end Bench.edit.hemisphere_rim_round_deleted
