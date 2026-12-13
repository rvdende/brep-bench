import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.hemisphere_both_sides

def solid (_ : Unit) : Res Solid := .ok ((ball o 6 \ ball o 4) ∩ halfSpace (-zAxis) 0)

end Bench.thicken.hemisphere_both_sides
