import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.tube

def solid (_ : Unit) : Res Solid := Sheet.thickened ⟨drill 0 0 5 (-1) 11, slice 0 10⟩ 1 0

end Bench.thicken.tube
