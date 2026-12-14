import cases.util
import LeanKernel.Round
open LeanKernel Solid Bench

namespace Bench.integration.nist_ctc_01

-- NIST's plate, from the sizes read off its reference.
def solid (_ : Unit) : Res Solid := do
  let c30 := root 3 / 2
  let near := 110 - 10 * c30; let far := 110 + 10 * c30; let run := 35 / root 3
  let outline := outlined (-350, 225) [.arc (-350, 175) true (-400, 175), .to (-400, -175), .arc (-350, -175) true (-350, -225), .to (-300, -225),
    .arc (-300, -175) true (-250, -175), .to (-250, -150), .arc (-225, -150) true (-225, -125), .to (-far - run, -125), .to (-far, -90),
    .arc (-110, -95) true (-near, -90), .to (-near + run, -125), .to (near - run, -125), .to (near, -90), .arc (110, -95) true (far, -90),
    .to (far + run, -125), .to (225, -125), .arc (225, -150) true (250, -150), .to (250, -175), .arc (300, -175) true (300, -225), .to (350, -225),
    .arc (350, -175) true (400, -175), .to (400, 175), .to (350, 225), .to (300, 225), .arc (300, 175) true (250, 175), .to (250, 150),
    .arc (225, 150) true (225, 125), .to (192.5, 125), .to (192.5, 110), .arc (182.5, 110) true (182.5, 100), .to (117.5, 100),
    .arc (117.5, 110) true (107.5, 110), .to (107.5, 125), .to (-107.5, 125), .to (-107.5, 110), .arc (-117.5, 110) true (-117.5, 100),
    .to (-182.5, 100), .arc (-182.5, 110) true (-192.5, 110), .to (-192.5, 125), .to (-225, 125), .arc (-225, 150) true (-250, 150),
    .to (-250, 175), .arc (-300, 175) true (-300, 225), .to (-350, 225)] (-100) 60
  let cy : Surd := 57.735 - 100 / root 3
  let ways : List P3 := [vec 1 0 0, vec (1 / 2) c30 0, vec (-1 / 2) c30 0, vec (-1) 0 0, vec (-1 / 2) (-c30) 0, vec (1 / 2) (-c30) 0]
  let wall := fun (n : P3) (d : Surd) => (Surf.plane n (d + n.y * cy), false)
  let level := fun (lo hi : Surd) => [(Surf.plane zAxis hi, false), (Surf.plane (-zAxis) (-lo), false)]
  let box := fun (r h : Rat) => some (⟨(-r, -r, 0), (r, r, h)⟩ : Box)
  let boss := prim (level 0 50 ++ ways.flatMap fun n => [wall n 50, (Surf.plane (n + zAxis) (95 + n.y * cy), false)]) (box 70 50)
  -- The slab milled underneath along both ways, with the boss on it, all sharp: the lugs' roots are rounded to 10 and the boss's to 5.
  let sharp := ((block (vec (-400) (-225) (-100)) (vec 400 225 0) ∪ boss) \ block (vec (-410) (-125) (-110)) (vec 410 125 (-50))) \
    block (vec (-250) (-235) (-110)) (vec 250 235 (-50))
  let part ← sharp.rounded fun p =>
    if p.z = 0 && p.x * p.x + (p.y - cy) * (p.y - cy) = 2500 then some 5
    else if p.z = -50 && (p.x * p.x = 62500 || p.y * p.y = 15625) then some 10 else none
  let four := fun (x y : Surd) => [(x, y), (-x, y), (-x, -y), (x, -y)]
  let slot ← drawnRound [((235, -25), 10), ((335, -25), 10), ((335, 25), 10), ((235, 25), 10)] (-60) 10
  let obround := block (vec (-325) (-20) (-60)) (vec (-245) 20 10) ∪ drill (-325) 0 20 (-60) 10 ∪ drill (-245) 0 20 (-60) 10
  let side := fun (x : Surd) => pointed (vec x (-125) (-25)) (vec 0 1 0) 10 10 45
  return cuts (outline ∩ part) ((four 325 175).map (fun (x, y) => drill x y 17.5 (-110) 10) ++
    (four 160 45).map (fun (x, y) => drill x y 12.5 (-60) 10) ++ [slot, obround, side 30, side (-30)])

end Bench.integration.nist_ctc_01
