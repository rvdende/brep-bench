import cases.util
open LeanKernel Solid Bench

namespace Bench.integration.ctc_03_metric_enclosure

-- The enclosure: a sheet 2 thick bent to inside radii of 6, from the sizes read off its reference.
def solid (_ : Unit) : Res Solid := do
  let T : Surd := 2; let R : Surd := 6; let Q := R + T
  let y0 : Surd := 0.08726; let z0 : Surd := 0.2; let xl : Surd := -241.3; let xr : Surd := -1.3
  let (y1, y2, y3, y4, y5) := (y0 + 44, y0 + 58, y0 + 428, y0 + 442, y0 + 486)
  let deck : Surd := 76.2; let notch : Surd := 57.7
  let hat ← onYZ (hatSection y0 y1 y2 y3 y4 y5 z0 deck T R xl xr)
  let corners := [(xr - 9, xr + 10), (xl - 10, xl + 9)].flatMap fun (a, b) =>
    [block (vec a (-10) notch) (vec b y2 100), block (vec a y3 notch) (vec b 500 100)]
  let feet := [(y0, (1 : Surd)), (y5, -1)].flatMap fun (e, s) =>
    let at_ := fun (x d : Surd) => ((x, e + s * d) : P2)
    let slab := fun (a b d : Surd) => extrude [at_ a (-5), at_ b (-5), at_ b d, at_ a d] (-5) 5
    -- (Its two corners' arcs are of circles a little off its sides, as the reference has them.)
    let round := fun (x : Surd) => let p := at_ x (26.0878483045146 - y0); drill p.1 p.2 (6 + 1e-12) (-5) 5
    [(xr, (-1 : Surd)), (xl, 1)].map (fun (c, s) => extrude [at_ (c + s * 12.5) 0, at_ c 12.5, at_ (c - s * 5) 12.5, at_ (c - s * 5) (-5), at_ (c + s * 12.5) (-5)] (-5) 5) ++
    [unions [slab (-184.3) (-58.3) 25, slab (-178.3) (-64.3) 32, round (-64.2159803113997), round (-178.3840196886)]]
  let mouths := [((-184.3 : Surd), (-1 : Surd)), (-58.3, 1)].map fun (x, s) => mouthRound x y0 s 1 R
  let holes := [(-21.3 : Surd), -221.3].flatMap fun x => [drill x (y0 + 19) 5.5 (-5) 5, drill x (y0 + 467) 5.5 (-5) 5]
  let openings := [(0 : Surd), 45, 90, 135].map (fun y => drill (-39.3) (y0 + 95.5 + y) 8 70 90) ++
    [drill (-61.3) (y0 + 333) 19 70 90, drill (-151.3) (y0 + 358) 25.5 70 90] ++
    [(-123.8 : Surd), -188.8].flatMap fun x => [block (vec (x - 10) (y0 + 123) 70) (vec (x + 10) (y0 + 213) 90),
      drill x (y0 + 123) 10 70 90, drill x (y0 + 213) 10 70 90]
  let hat := cuts hat (corners ++ feet ++ mouths ++ holes ++ openings)
  let axis := deck + T + R
  let up ← onXZ (outlined (xl, deck) [.to (xl, deck + T), .arc (xl, axis) true (xl - R, axis), .to (xl - R, 129.2), .to (xl - Q, 129.2),
    .to (xl - Q, axis), .arc (xl, axis) true (xl, deck)] y2 y3)
  let clips ← [(y2, (1 : Surd)), (y3, -1)].mapM fun (e, s) =>
    onYZ (extrude [(e, 104.2), (e + s * 25, 129.2), (e + s * 25, 135), (e - s * 5, 135), (e - s * 5, 104.2)] (xl - 14) (xl - 2))
  let bend ← onXZ (outlined (xr, deck) [.arc (xr, axis) true (xr + Q, axis), .to (xr + R, axis), .arc (xr, axis) true (xr, deck + T), .to (xr, deck)] y2 y3)
  let (low, high, top, corner) : Surd × Surd × Surd × Surd := (101.2, 116.2, 113.2, 103.7)
  let wall ← onYZ (outlined (y2, axis) [.to (y2, corner), .arc (y2 + 12.5, corner) true (y2 + 12.5, high), .to (y0 + 101.5, high), .to (y0 + 116.5, low),
    .to (y0 + 180.5, low), .to (y0 + 180.5, top), .to (y0 + 305.5, top), .to (y0 + 305.5, low), .to (y0 + 369.5, low), .to (y0 + 384.5, high),
    .to (y3 - 12.5, high), .arc (y3 - 12.5, corner) true (y3, corner), .to (y3, axis), .to (y2, axis)] (xr + R) (xr + Q))
  let h := root 2 / 2; let cx := xr + Q + R
  let on := fun (s y r : Surd) => (vec (cx - R * h + s * h) y (top + R * h + s * h), r)
  let tab ← leaningTab cx top T R (y0 + 180.5) (y0 + 305.5) 61.5 12.5
    (on 31 (y0 + 243) 13.5 :: [(17 : Surd), 49].flatMap fun s => [on s (y0 + 224) 2.5, on s (y0 + 262) 2.5])
  return unions [hat, cuts up clips, bend, wall, tab]

end Bench.integration.ctc_03_metric_enclosure
