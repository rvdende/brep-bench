import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tetrahedron_screwed

def solid (_ : Unit) : Res Net.Shape :=
  let (a, b, c, d) := (pt 5 1 1, pt 5 (-1) (-1), pt 3 1 (-1), pt 3 (-1) 1)
  .ok (({ rise := 5, start := 0, stop := 3 * pi } : Net.Screw).sweep (Net.convex #[#[a, b, c], #[a, b, d], #[a, c, d], #[b, c, d]]))

end Bench.swept.tetrahedron_screwed
