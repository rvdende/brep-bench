import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.hemisphere_both_sides

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨ball o 5, halfSpace (-zAxis) 0⟩ 1 1

end Bench.thicken.hemisphere_both_sides
