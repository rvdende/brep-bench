import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.sphere_open_at_a_cap

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3).shell 1 (facing zAxis 3)

end Bench.shell.sphere_open_at_a_cap
