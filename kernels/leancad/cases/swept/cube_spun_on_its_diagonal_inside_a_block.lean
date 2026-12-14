import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.cube_spun_on_its_diagonal_inside_a_block

def solid (_ : Unit) : Res Net.Shape :=
  let cube := Net.box (pt (-1) (-1) (-1)) (pt 1 1 1)
  .ok (Net.box (pt (-3) (-3) (-3)) (pt 3 3 3) \ (Net.Motion.turning (pt 0 0 0) (pt 1 1 1).unit 0 (2 * pi)).steady cube true)

end Bench.swept.cube_spun_on_its_diagonal_inside_a_block
