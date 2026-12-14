import cases.util
import LeanKernel.Follow
import LeanKernel.Around
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.five_axis_dome

def solid (_ : Unit) : Res Net.Shape :=
  let o := pt 0 0 0; let up := pt 0 0 1
  -- The way out of the dome at a latitude and a longitude, and the level line the trunnion turns about there.
  let n := fun (l f : Float) => let (l, f) := (degF l, degF f); pt (l.cos * f.cos) (l.cos * f.sin) l.sin
  let level := fun (f : Float) => pt (degF f).sin (-(degF f).cos) 0
  let blank := Net.rod o (pt 0 0 45) 50
  -- The whole is the same a twelfth round: worked out between walls half way from the middle of a pass to where the next takes over.
  let a := degF 15.5
  let f : Frame := { x := pt a.cos a.sin 0, y := pt (-a.sin) a.cos 0 }
  let part := (blank.around 12 70 f).onePart.side
  let cut := fun (tool : Shape) (start : Pt) (l : Array Net.Go) => tool.along (Net.course start l) blank.skins part
  -- 1. Level rings, the largest of each first.
  let bull := Net.turned (Frame.along o up) #[.line (0, 0) (6, 0), .arc (6, 2) 2 (-pi / 2) 0, .line (8, 2) (8, 40), .line (8, 40) (0, 40)]
  let rings := (#[41, 36, 31, 26, 21, 16, 11, 6] : Array Float).flatMap fun (z : Float) => (Array.range 5).reverse.flatMap fun (m : Nat) =>
    let r := (max 0 (1600 - z * z)).sqrt + 9 + 12 * m.real
    if r < 58 then (#[.to (pt r 0 50), .to (pt r 0 z), .round o up (2 * pi), .to (pt r 0 50)] : Array Net.Go) else #[]
  -- 2. The ball-end mill as it stands at latitude 3 on the first meridian, its tip at the origin.
  let ball := Net.turned (Frame.along o (n 3 0)) #[.arc (0, 4) 4 (-pi / 2) 0, .line (4, 4) (4, 40), .line (4, 40) (0, 40)]
  let climbs := (Array.range 180).flatMap fun (k : Nat) =>
    let f := 2 * k.real
    (#[.to ((n 3 f).smul 40), .round o (level f) (degF 72), .to ((n 75 f).smul 90), .round o (level f) (degF (-72)), .round o up (degF 2)] : Array Net.Go)
  let circles := (Array.range 15).flatMap fun (k : Nat) =>
    let l := 75 + k.real
    (#[.to ((n l 0).smul 40), .round o up (2 * pi), .to ((n l 0).smul 90), .round o (level 0) (degF 1)] : Array Net.Go)
  let finish := (climbs.push (.round o (level 0) (degF 72)) ++ circles) ++ (#[.to (pt 0 0 40), .to (pt 0 0 90)] : Array Net.Go)
  -- 3. and 4. At twelve places, straight in and out.
  let spots := fun (deep : Float) => (Array.range 12).flatMap fun (k : Nat) =>
    let a := n 40 (15 + 30 * k.real)
    (#[.to (a.smul deep), .to (a.smul 70), .round o up (degF 30)] : Array Net.Go)
  let a := n 40 15
  let drill := Net.turned (Frame.along o a) (Net.outline #[(0, 0), (2.5, 2.5), (2.5, 40), (0, 40)])
  .ok ((blank.less #[cut bull (pt 58 0 50) rings, cut ball ((n 3 0).smul 90) finish, cut (Net.rod o (a.smul 40) 5) (a.smul 70) (spots 38.5),
    cut drill (a.smul 70) (spots 30)]).around 12 70 f)

end Bench.cnc.five_axis_dome
