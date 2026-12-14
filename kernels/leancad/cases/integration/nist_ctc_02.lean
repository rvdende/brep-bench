import cases.util
open LeanKernel Solid Bench
open Net (Pt Shape Frame drawn rounded moulded extruded casting splayed)
open scoped FloatConst

namespace Bench.integration.nist_ctc_02

abbrev Plan := Array (Float × Float)

/-- An outline of straight sides, anticlockwise, with every side moved in. -/
def inset (l : Plan) (d : Float) : Plan :=
  let n := l.size
  let way := fun (a b : Float × Float) => let x := b.1 - a.1; let y := b.2 - a.2; let m := (x * x + y * y).sqrt; (-y / m, x / m)
  (Array.range n).map fun i =>
    let p := l[i]!; let a := way l[(i + n - 1) % n]! p; let b := way p l[(i + 1) % n]!
    let k := d / (1 + a.1 * b.1 + a.2 * b.2)
    (p.1 + k * (a.1 + b.1), p.2 + k * (a.2 + b.2))

-- NIST's cast housing, from the sizes read off its reference.
def solid (_ : Unit) : Res Net.Shape := do
  let both := #[1.0, -1]
  let up := pt 0 0 1
  let on := fun (s : Float) (b : Shape) => inFrame { x := pt s 0 0 } b
  let k := (degF 3).tan; let c := (degF 3).cos; let s3 := (degF 3).sin; let slope := (degF 5).tan
  let loop := fun (l : Plan) => drawn l.back! (l.toList.map .to)
  let grown := fun (l : Plan) (r : Float) => rounded ((inset l (-r)).map fun p => (p, r))
  -- (A drill's flat at its mouth is out of the body, and so is none of its sheets.)
  let bore := fun (p way : Pt) (l : Plan) => let o := Net.outline l; Net.turned (Frame.along p way) (o.extract 1 o.size)
  let hole := fun (p way : Pt) (r deep : Float) => bore p way #[(0, -5), (r, -5), (r, deep), (0, deep + r / (degF 59).tan)]
  -- The shell and the cavity 40 in from it: a hexagon run on into a rectangle, its walls leaning 2° in as they go down.
  let plan : Plan := #[(-250, 0), (250, 0), (250, 400), (175, 530), (175, 780), (-175, 780), (-175, 530), (-250, 400)]
  let tub := fun (l : Plan) (z : Float) => casting {} l 0 15 (pt 0 0 z) (-up) (degF 2) 25
  let shell ← tub plan (-330)
  let cavity ← tub (inset plan (40 / (degF 2).cos)) (-290)
  -- The foot under it, drawn from where its root of 10 ends on the floor, so that its sides meet mitred.
  let toe := (10 + 20 * s3) / c
  let foot := moulded {} (loop (inset #[(-135, 115), (135, 115), (135, 365), (82.5, 465), (-82.5, 465), (-135, 365)] (-toe)))
    (drawn (-toe, -360) [.to (-10 * c, -340 + 10 * s3), .round (0, -340) false (0, -330), .to (0, -320)])
  -- The lugs, leaning 3° in as they go down from 40 to a floor that falls by 5° toward the shell: the wide one notched, and for
  -- its root the whole without the notch.
  let w := 115 * (degF 10).tan; let n := 35 * (degF 10).tan
  let lug := fun (rim : Float) (l : Plan) => casting {} l 40 55 (pt rim 0 (-40)) (pt slope 0 (-1)) (degF 3) 10
  let wide ← lug 340 #[(225, 50 - w), (340, 50), (340, 140), (305, 140 + n), (305, 260 - n), (340, 260), (340, 350), (225, 350 + w)]
  let whole ← lug 340 #[(225, 50 - w), (340, 50), (340, 350), (225, 350 + w)]
  let narrow ← lug 265 #[(150, 574 - w), (265, 574), (265, 690), (150, 690 + w)]
  -- The side pads, ellipses leaning 3° out as they go in to the shell, and the round ends, the same.
  let pad := splayed ⟨pt 265 200 (-185), pt 0 1 0, pt 0 0 (-1), pt (-1) 0 0⟩ (oval 120 90) 35 (degF 3)
  let ends := #[(-40.0, 1.0), (820, -1)].map fun (y, s) =>
    Net.turned (Frame.along (pt 0 y (-140)) (pt 0 s 0)) (Net.outline #[(0, 0), (100, 0), (100 + 60 * k, 60), (0, 60)])
  -- Each stands on one flat wall of the shell, its root filled to 10. (Not over the lugs: they are cut off at 40.)
  let wall := fun (p out : Pt) => Net.halfSpace p (out - up.smul (degF 2).tan) 500
  let roots := (both.flatMap fun s => #[(whole, 250.0), (narrow, 175), (pad, 250)].flatMap fun (b, x) =>
      Net.ways (on s b) (wall (pt (s * x) 380 0) (pt s 0 0)) 10 true fun p => p.z < 40) ++
    Net.ways ends[0]! (wall (pt 0 0 0) (pt 0 (-1) 0)) 10 true ++ Net.ways ends[1]! (wall (pt 0 780 0) (pt 0 1 0)) 10 true
  let sides := both.flatMap fun s => #[wide, narrow, pad].map (on s)
  let body := ((sides ++ ends).push foot).foldl (· ∪ ·) shell
  -- All of it cut off at `z = 0` but for the lugs, up to 40 beyond a step with a root of 6.
  let steps := both.flatMap fun s => #[(270.0, 0.0, 500.0), (195, 545, 730)].map fun (a, y0, y1) =>
    on s (extruded ⟨pt 0 0 0, pt 1 0 0, up, pt 0 (-1) 0⟩ (drawn (a - 6, -10) [.to (400, -10), .to (400, 40), .to (a, 40), .to (a, 6),
      .round (a - 6, 6) false (a - 6, 0), .to (a - 6, -10)]) (-y1) (-y0))
  let body := body.filled roots 15 ∩ steps.foldl (· ∪ ·) (Net.halfSpace (pt 0 380 0) up 600)
  -- The recess in the foot, its ceiling's rim rounded to 8: more than its corners are there, so those end in a tip.
  let x := -(8 + 22 * s3) / c
  let recess := moulded {} (grown #[(82, 168), (82, 351.9332), (50.4649, 412), (-50.4649, 412), (-82, 351.9332), (-82, 168)] 8)
    (drawn (10 * k, -370) [.to (x + 8 * c, -338 + 8 * s3), .round (x, -338) true (x, -330)])
  let slot := extruded {} (grown #[(20, 211), (20, 361), (-20, 361), (-20, 211)] 15) (-340) (-280)
  let eye := Net.rod (pt 0 286 (-341)) (pt 0 286 (-279)) 60
  let ring : Plan := #[(91, 159), (91, 354.1521), (55.9048, 421), (-55.9048, 421), (-91, 354.1521), (-91, 159)]
  let groove := extruded {} (grown ring 18) (-365) (-352) \ extruded {} (grown ring 10) (-366) (-351)
  -- The stepped bores through the pads, and the lugs' bolt holes, spot-faced from below.
  let bores := #[(-40.0, 1.0), (820, -1)].map (fun (y, s) => bore (pt 0 y (-140)) (pt 0 s 0)
      #[(0, -10), (60, -10), (60, 8), (20, 8), (20, 57), (37.5, 57), (37.5, 65), (57.5, 65), (57.5, 100), (0, 100)]) ++
    both.flatMap fun s => #[bore (pt (s * 265) 200 (-185)) (pt (-s) 0 0)
      #[(0, -10), (50, -10), (50, 8), (26, 8), (26, 40), (57.5, 40), (57.5, 75), (0, 75)]] ++
    #[(302.0, 97.0), (302, 302), (227, 635)].map fun (x, y) => bore (pt (s * x) y 50) (-up) #[(0, 0), (11, 0), (11, 91), (30, 91), (30, 120), (0, 120)]
  -- The drilled holes: in the top, in the side pads and in the foot.
  let drills := both.flatMap fun s =>
    (#[(35, 20), (110, 20), (185, 20), (35, 760), (110, 760), (230, 60), (230, 135), (230, 210), (230, 285), (230, 360), (207, 435),
      (169, 500), (155, 560), (155, 635), (155, 710)] : Plan).map (fun (x, y) => hole (pt (s * x) y 0) (-up) 5.05 30) ++
    (#[(112, -185), (288, -185), (126.83, -145), (126.83, -225), (171.1, -117), (171.1, -253), (228.9, -117), (228.9, -253),
      (273.17, -145), (273.17, -225)] : Plan).map (fun (y, z) => hole (pt (s * 265) y z) (pt (-s) 0 0) 4.19 25) ++
    (#[(122, 128), (122, 176), (122, 224), (122, 272), (122, 320), (122, 361.795), (25, 128), (74, 128), (25, 452), (74.6423, 452),
      (97.9523, 407.6)] : Plan).map fun (x, y) => hole (pt (s * x) y (-360)) up 4.19 25
  let dowels := #[hole (pt 216 25 0) (-up) 6 25, hole (pt (-150) 755 0) (-up) 6 25]
  .ok (body.less (#[cavity, recess, slot, eye, groove] ++ bores ++ drills ++ dowels))

end Bench.integration.nist_ctc_02
