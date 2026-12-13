import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.sphere_opening_sealed

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 4.5).shell 1 (facing zAxis 4.5)

end Bench.shell.sphere_opening_sealed
