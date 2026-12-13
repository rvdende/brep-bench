import cases.util
open LeanKernel Solid Bench

namespace Bench.integration.nist_ctc_01

-- NIST's plate, from the sizes read off its reference.
def solid (_ : Unit) : Res Solid := do
  let c30 := root 3 / 2
  let near := 110 - 10 * c30; let far := 110 + 10 * c30; let run := 35 / root 3
  let stock := outlined (-350, 225) [.arc (-350, 175) true (-400, 175), .to (-400, -175), .arc (-350, -175) true (-350, -225), .to (-300, -225),
    .arc (-300, -175) true (-250, -175), .to (-250, -150), .arc (-225, -150) true (-225, -125), .to (-far - run, -125), .to (-far, -90),
    .arc (-110, -95) true (-near, -90), .to (-near + run, -125), .to (near - run, -125), .to (near, -90), .arc (110, -95) true (far, -90),
    .to (far + run, -125), .to (225, -125), .arc (225, -150) true (250, -150), .to (250, -175), .arc (300, -175) true (300, -225), .to (350, -225),
    .arc (350, -175) true (400, -175), .to (400, 175), .to (350, 225), .to (300, 225), .arc (300, 175) true (250, 175), .to (250, 150),
    .arc (225, 150) true (225, 125), .to (192.5, 125), .to (192.5, 110), .arc (182.5, 110) true (182.5, 100), .to (117.5, 100),
    .arc (117.5, 110) true (107.5, 110), .to (107.5, 125), .to (-107.5, 125), .to (-107.5, 110), .arc (-117.5, 110) true (-117.5, 100),
    .to (-182.5, 100), .arc (-182.5, 110) true (-192.5, 110), .to (-192.5, 125), .to (-225, 125), .arc (-225, 150) true (-250, 150),
    .to (-250, 175), .arc (-300, 175) true (-300, 225), .to (-350, 225)] (-100) 0
  -- The mill under the plate, `w` either side of the middle, its upper edges rounded to 10.
  let relief := fun (w l : Surd) => outlined (-w, -110) [.to (w, -110), .to (w, -60), .arc (w - 10, -60) true (w - 10, -50),
    .to (10 - w, -50), .arc (10 - w, -60) true (-w, -60), .to (-w, -110)] (-l) l
  let alongX ← onYZ (relief 125 410)
  let alongY ← onXZ (relief 250 235)
  let cy : Surd := 57.735 - 100 / root 3
  let ways : List P3 := [vec 1 0 0, vec (1 / 2) c30 0, vec (-1 / 2) c30 0, vec (-1) 0 0, vec (-1 / 2) (-c30) 0, vec (1 / 2) (-c30) 0]
  let wall := fun (n : P3) (d : Surd) => (Surf.plane n (d + n.y * cy), false)
  let level := fun (lo hi : Surd) => [(Surf.plane zAxis hi, false), (Surf.plane (-zAxis) (-lo), false)]
  let box := fun (r h : Rat) => some (⟨(-r, -r, 0), (r, r, h)⟩ : Box)
  let boss := prim (level 0 50 ++ ways.flatMap fun n => [wall n 50, (Surf.plane (n + zAxis) (95 + n.y * cy), false)]) (box 70 50)
  -- Under 5 high it stands out to 55, but for the round along each side.
  let foot := prim (level 0 5 ++ ways.flatMap fun n => [wall n 55, (Surf.cyl (vec (55 * n.x) (55 * n.y + cy) 5) (zAxis.cross n) 25, true)]) (box 70 5)
  let four := fun (x y : Surd) => [(x, y), (-x, y), (-x, -y), (x, -y)]
  let slot ← drawnRound [((235, -25), 10), ((335, -25), 10), ((335, 25), 10), ((235, 25), 10)] (-60) 10
  let obround := block (vec (-325) (-20) (-60)) (vec (-245) 20 10) ∪ drill (-325) 0 20 (-60) 10 ∪ drill (-245) 0 20 (-60) 10
  let side := fun (x : Surd) => pointed (vec x (-125) (-25)) (vec 0 1 0) 10 10 45
  return cuts (((stock \ alongX) \ alongY) ∪ boss ∪ foot) ((four 325 175).map (fun (x, y) => drill x y 17.5 (-110) 10) ++
    (four 160 45).map (fun (x, y) => drill x y 12.5 (-60) 10) ++ [slot, obround, side 30, side (-30)])

end Bench.integration.nist_ctc_01
