import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path drawn rounded moulded extruded)
open scoped FloatConst

namespace Bench.integration.nist_ctc_02

abbrev Plan := Array (Float × Float)

/-- A convex outline, anticlockwise, with every side moved in. -/
def inset (l : Plan) (d : Float) : Plan :=
  let n := l.size
  let way := fun (a b : Float × Float) => let x := b.1 - a.1; let y := b.2 - a.2; let m := (x * x + y * y).sqrt; (-y / m, x / m)
  (Array.range n).map fun i =>
    let p := l[i]!; let a := way l[(i + n - 1) % n]! p; let b := way p l[(i + 1) % n]!
    let k := d / (1 + a.1 * b.1 + a.2 * b.2)
    (p.1 + k * (a.1 + b.1), p.2 + k * (a.2 + b.2))

/-- What convex plans at `level` make together, their walls leaning in as they go down to one floor (its height by x), every
edge rounded by a ball of radius `r`: each plan's core grown by it, and the corners between one and the next (those `near`
takes) filled first, so that the round at the floor goes on round them. Open at `top`, for what cuts it there. -/
def casting (parts : Array Plan) (floor : Float → Float) (level top lean r : Float) (near : Pt → Bool := fun _ => true) : Shape :=
  let k := (degF lean).tan; let t := floor 1 - floor 0
  let piece := fun (l : Plan) =>
    let ring := fun (z : Float) => (inset l ((level - z) * k + r * (1 + k * k).sqrt)).map fun (x, y) => pt x y z
    -- (Each corner goes down its line as far as the core's floor.)
    let over := fun (p : Pt) => floor p.x + r * (1 + t * t).sqrt - p.z
    let low := (ring level).zipWith (fun a b => a.mix b (over a / (over a - over b))) (ring (level - 100))
    let high := ring top
    let n := l.size
    let faces := #[low, high] ++ (Array.range n).map fun i => let j := (i + 1) % n; #[low[i]!, low[j]!, high[j]!, high[i]!]
    let planes := outward faces
    (⟨((Net.between low high).offset r).skins.filter fun s =>
        let m := s.at_ 0.5 0.5; m.z < top && (parts.size == 1 || (m.z - floor m.x).abs > 1e-6 * r),
      fun p => farFrom planes p - r, false⟩ : Shape)
  let l := parts.map piece
  let all := (l.extract 1 l.size).foldl (· ∪ ·) l[0]!
  if parts.size == 1 then all else
    -- (One floor to them all.)
    let c := parts.flatten
    let (lo, hi) := c.foldl (fun (a, b) (x, y) => (Net.lower a (pt x y 0), Net.upper b (pt x y 0))) (pt 1e300 1e300 0, pt (-1e300) (-1e300) 0)
    let m := (lo + hi).smul 0.5; let h := (hi - lo).smul 0.5317
    let sheet := Net.flat (pt m.x m.y (floor m.x)) (pt h.x 0 (h.x * t)) (pt 0 h.y 0)
    -- (The walls somewhat longer than they are: the floor may be lower at the one than at the other.)
    let walls := fun (b : Shape) =>
      (⟨(b.skins.filter fun s => s.form matches .plane ..).map (·.wider 0.1), b.side, false⟩ : Shape)
    let corners := (Array.range (l.size - 1)).flatMap fun i => (Net.ways (walls l[i]!) (walls l[i + 1]!) r true near).map fun s =>
      let p := s.path 0.5
      s.footed (Net.halfSpace (pt p.x p.y (floor p.x)) (pt t 0 (-1)) (8 * r)) r (1.5 * r)
    corners.foldl (· ∪ ·) (⟨all.skins.push sheet, all.side, false⟩ : Shape)

-- NIST's cast housing, from the sizes read off its reference.
def solid (_ : Unit) : Res Net.Shape :=
  let both := #[1.0, -1]
  let up := pt 0 0 1
  let on := fun (s : Float) (b : Shape) => inFrame { x := pt s 0 0 } b
  let k := (degF 3).tan; let c := (degF 3).cos; let s3 := (degF 3).sin
  let loop := fun (l : Plan) => drawn l.back! (l.toList.map .to)
  let grown := fun (l : Plan) (r : Float) => rounded ((inset l (-r)).map fun p => (p, r))
  -- (A drill's flat at its mouth is out of the body, and so is none of its sheets.)
  let bore := fun (p way : Pt) (l : Plan) => let o := Net.outline l; Net.turned (Frame.along p way) (o.extract 1 o.size)
  let hole := fun (p way : Pt) (r deep : Float) => bore p way #[(0, -5), (r, -5), (r, deep), (0, deep + r / (degF 59).tan)]
  -- The shell and the cavity 40 in from it: a hexagon run on into a rectangle.
  let plan : Array Plan := #[#[(-250, 0), (250, 0), (250, 400), (100, 660), (-100, 660), (-250, 400)],
    #[(175, 200), (175, 780), (-175, 780), (-175, 200)]]
  let tub := fun (l : Array Plan) (z : Float) => casting l (fun _ => z) 0 15 2 25 fun p => 450 < p.y && p.y < 600
  let cavity := tub (plan.map (inset · (40 / (degF 2).cos))) (-290)
  -- The foot under it, drawn from where its root of 10 ends on the floor, so that its sides meet mitred.
  let toe := (10 + 20 * s3) / c
  let foot := moulded {} (loop (inset #[(-135, 115), (135, 115), (135, 365), (82.5, 465), (-82.5, 465), (-135, 365)] (-toe)))
    (drawn (-toe, -360) [.to (-10 * c, -340 + 10 * s3), .round (0, -340) false (0, -330), .to (0, -320)])
  -- (It, the pads and the round ends go some way into the shell: without the flat they end on in there.)
  let foot := { foot with skins := foot.skins.pop }
  -- The lugs: the wide one, notched, of two prongs and what is between them; and for its root the whole without the notch.
  let w := 115 * (degF 10).tan
  let lug := fun (rim : Float) (l : Array Plan) => casting l (fun x => -40 - (rim - x) * (degF 5).tan) 40 55 3 10 fun p => p.x > 285
  let wide := lug 340 #[#[(225, 50 - w), (340, 50), (340, 140), (225, 140 + w)], #[(225, 90), (305, 90), (305, 310), (225, 310)],
    #[(225, 260 - w), (340, 260), (340, 350), (225, 350 + w)]]
  let whole := lug 340 #[#[(225, 50 - w), (340, 50), (340, 350), (225, 350 + w)]]
  let narrow := lug 265 #[#[(150, 574 - w), (265, 574), (265, 690), (150, 690 + w)]]
  -- The side pads, by hand: an ellipse's walls leaning 3° out, at each depth the curve that far beside it.
  let rim := oval 120 90
  let pad := inFrame ⟨pt 265 200 (-185), pt 0 1 0, pt 0 0 (-1), pt (-1) 0 0⟩
    ⟨(stacked #[rim, rim.map fun f => atZ 35 (Net.Path.beside f (35 * k))]).skins.extract 0 8, fun p =>
      let ends := max (-p.z) (p.z - 35)
      let out := max ends (max (p.x.abs - 125) (p.y.abs - 95))
      if out > 5 then out else max ends (ovalFar 120 90 (pt p.x p.y 0) - k * p.z), false⟩
  let ends := #[(-40.0, 1.0), (820, -1)].map fun (y, s) =>
    Net.turned (Frame.along (pt 0 y (-140)) (pt 0 s 0)) (Net.outline #[(0, 0), (100, 0), (100 + 60 * k, 60), (0, 60)]).pop
  -- Each stands on one flat wall of the shell, its root filled to 10.
  let wall := fun (p out : Pt) => Net.halfSpace p (out - up.smul (degF 2).tan) 500
  let roots := (both.flatMap fun s => #[(whole, 250.0), (narrow, 175), (pad, 250)].flatMap fun (b, x) =>
      Net.ways (on s b) (wall (pt (s * x) 380 0) (pt s 0 0)) 10 true) ++
    Net.ways ends[0]! (wall (pt 0 0 0) (pt 0 (-1) 0)) 10 true ++ Net.ways ends[1]! (wall (pt 0 780 0) (pt 0 1 0)) 10 true
  let sides := both.flatMap fun s => #[wide, narrow, pad].map (on s)
  let body := ((sides ++ ends).push foot).foldl (· ∪ ·) (tub plan (-330))
  -- All of it cut off at `z = 0` but for the lugs, up to 40 beyond a step with a root of 6.
  let steps := both.flatMap fun s => #[(270.0, 0.0, 500.0), (195, 545, 730)].map fun (a, y0, y1) =>
    on s (extruded ⟨pt 0 0 0, pt 1 0 0, up, pt 0 (-1) 0⟩ (drawn (a - 6, -10) [.to (400, -10), .to (400, 40), .to (a, 40), .to (a, 6),
      .round (a - 6, 6) false (a - 6, 0), .to (a - 6, -10)]) (-y1) (-y0))
  let body := body.filled roots 15 ∩ steps.foldl (· ∪ ·) (Net.halfSpace (pt 0 380 0) up 600)
  -- The recess in the foot, its ceiling's rim rounded to 8: more than its corners are there, so each corner's ring goes
  -- through its own axis. It is parted there, what is past the axis is left out, and the rest is followed as a spline.
  let x := -(8 + 22 * s3) / c; let h := (64 - (8 + x) * (8 + x)).sqrt
  let recess := moulded {} (grown #[(82, 168), (82, 351.9332), (50.4649, 412), (-50.4649, 412), (-82, 351.9332), (-82, 168)] 8)
    (drawn (10 * k, -370) [.to (x + 8 * c, -338 + 8 * s3), .round (x, -338) true (-8, -338 + h), .round (x, -338) true (x, -330)])
  let recess : Shape := ⟨(recess.skins.filter fun f => (recess.side (f.at_ 0.5 0.5)).abs < 1e-6).map fun f => match f.form with
    | .ring _ _ R _ => if R < 0 then { f with form := .spline } else f
    | _ => f, recess.side, false⟩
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
