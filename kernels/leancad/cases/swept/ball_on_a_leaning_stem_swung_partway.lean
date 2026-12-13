import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ball_on_a_leaning_stem_swung_partway

def solid (_ : Unit) : Res Net.Shape :=
  let tool := Net.ball (pt 10 0 0) 0.8 ∪ Net.rod (pt 10 0 0) (pt 10 (3 * (degF 20).sin) (3 * (degF 20).cos)) 0.4
  .ok (ringPart 1 0 60 \ ({ rise := 0, start := degF (-140), stop := degF 30 } : Net.Screw).sweep tool)

end Bench.swept.ball_on_a_leaning_stem_swung_partway
