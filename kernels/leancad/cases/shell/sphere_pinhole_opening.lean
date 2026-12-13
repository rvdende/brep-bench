import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.sphere_pinhole_opening

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3.9999).shell 1 (facing zAxis 3.9999)

end Bench.shell.sphere_pinhole_opening
