import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.turned_shaft

def solid (_ : Unit) : Res Solid :=
  revolvePath (0, 0) [.to (20, 0), .to (20, 60), .to (16, 60), .arc (16, 64) false (12, 64), .to (12, 160), .to (0, 160)]

end Bench.parts.turned_shaft
