import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.hemisphere_to_its_center

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨ball o 5, halfSpace (-zAxis) 0⟩ 0 5

end Bench.thicken.hemisphere_to_its_center
