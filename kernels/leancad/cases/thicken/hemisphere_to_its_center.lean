import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.hemisphere_to_its_center

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace (-zAxis) 0).hollowed 5 fun s => s.kind = "plane"

end Bench.thicken.hemisphere_to_its_center
