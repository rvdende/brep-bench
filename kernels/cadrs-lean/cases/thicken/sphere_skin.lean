import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.sphere_skin

def solid (_ : Unit) : Res Solid := (ball o 5).wrapped 1 fun _ => false

end Bench.thicken.sphere_skin
