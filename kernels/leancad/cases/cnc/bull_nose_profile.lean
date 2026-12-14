import cases.util
import LeanKernel.Follow
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.bull_nose_profile

def solid (_ : Unit) : Res Net.Shape :=
  let up := pt 0 0 1
  let d := (2500 - 1200 * (3 : Float).sqrt).sqrt
  let about := fun (r a : Float) => pt (60 + r * (degF a).cos) (60 + r * (degF a).sin) 0
  -- Half of what each lobe turns by; a lobe and a valley together turn by a sixth of a whole turn.
  let half := pi - ((30 * 30 + d * d - 40 * 40) / (2 * 30 * d)).acos
  let lap := fun (z : Float) =>
    let arcs := (Array.range 6).flatMap fun k =>
      (#[.round (about 40 (60 * k.real + 30)) up (pi / 3 - 2 * half),
        .round (about 30 (60 * k.real + 60)) up (if k = 5 then half else 2 * half)] : Array Net.Go)
    (#[.to (pt 102 60 z), .round (about 30 0) up half] : Array Net.Go) ++ arcs
  let path := Net.course (pt 102 60 5) (((#[-4, -8, -10] : Array Float).flatMap lap).push (.to (pt 102 60 5)))
  let mill := Net.turned (Frame.along (pt 0 0 0) up)
    #[.line (0, 0) (2.5, 0), .arc (2.5, 1.5) 1.5 (-pi / 2) 0, .line (4, 1.5) (4, 25), .line (4, 25) (0, 25)]
  let plate := Net.box (pt 0 0 (-16)) (pt 120 120 0)
  .ok (plate \ mill.along path plate.skins)

end Bench.cnc.bull_nose_profile
