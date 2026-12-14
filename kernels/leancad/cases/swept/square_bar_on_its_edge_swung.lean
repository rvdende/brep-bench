import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.square_bar_on_its_edge_swung

def solid (_ : Unit) : Res Net.Shape :=
  let l := #[pt 4 0 0, pt 6 (-2) 0, pt 8 0 0, pt 6 2 0]
  .ok ((swing 0 90).steady (Net.between l (l.map (· + pt 0 0 3))))

end Bench.swept.square_bar_on_its_edge_swung
