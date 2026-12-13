import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.hemisphere

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∩ halfSpace (vec 0 0 (-1)) 0)

end Bench.boolean.hemisphere
