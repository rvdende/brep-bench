import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bar_turned_facing_the_axis

def solid (_ : Unit) : Res Net.Shape :=
  let a := degF 20
  let bar := Net.boxIn ⟨pt 10 0 0, pt a.cos 0 (-a.sin), pt 0 1 0, pt a.sin 0 a.cos⟩ (pt 0 (-2) (-3)) (pt 3 2 3)
  .ok (ringPart 1 0 60 \ (swing (-140) 140).steady bar true)

end Bench.swept.bar_turned_facing_the_axis
