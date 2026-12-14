import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.spherical_cap

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨ball o 10, halfSpace (-zAxis) (-6)⟩ 2 0

end Bench.thicken.spherical_cap
