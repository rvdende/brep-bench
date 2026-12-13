import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.oblate_spheroid

def solid (_ : Unit) : Res Solid := .ok (spheroid 6 3)

end Bench.geometry.oblate_spheroid
