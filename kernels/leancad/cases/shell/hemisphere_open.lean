import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.hemisphere_open

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 0).shell 1 (facing zAxis 0)

end Bench.shell.hemisphere_open
