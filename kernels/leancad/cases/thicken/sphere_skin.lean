import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.sphere_skin

def solid (_ : Unit) : Res Solid := Sheet.thickened { of := ball o 5 } 1 0

end Bench.thicken.sphere_skin
