import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.ellipsoid_half

def solid (_ : Unit) : Res Solid := .ok (egg ∩ halfSpace (-zAxis) 0)

end Bench.geometry.ellipsoid_half
