import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.shelf_bracket

def solid (_ : Unit) : Res Solid :=
  -- Its outline is drawn in x and z, and the plate stands 5 either side of y = 0.
  (extrudePath (0, 0) [.to (20, 0), .to (20, 92), .arc (28, 92) false (28, 100), .to (100, 100), .to (100, 120),
    .to (0, 120)] (-5) 5).upright

end Bench.parts.shelf_bracket
