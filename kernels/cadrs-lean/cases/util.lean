/-
Shapes more than one case starts from.
-/
import LeanKernel
open LeanKernel Solid

namespace Bench

def o : P3 := vec 0 0 0
def zAxis : P3 := vec 0 0 1
def washerOutline : List P2 := [(6, 0), (10, 0), (10, 4), (6, 4)]
def cube (a : Surd) : Solid := block o (vec a a a)
def blockA : Solid := block o (vec 10 10 10)
def blockB : Solid := block (vec 5 5 0) (vec 15 15 10)
def drill (x y r lo hi : Surd) : Solid := Solid.cylinder (vec x y lo) (vec x y hi) r
def chainOfThreeBalls : Solid := ball o 5 ∪ ball (vec 7 0 0) 4 ∪ ball (vec 10 4 0) 3
def bars : Solid × Solid := (Solid.cylinder (vec (-15) 0 0) (vec 15 0 0) 5, Solid.cylinder (vec 0 (-15) 0) (vec 0 15 0) 5)
def octahedron (a : Surd) : Solid :=
  let s : List Surd := [1, -1]
  prim (s.flatMap fun x => s.flatMap fun y => s.map fun z => (.plane (vec x y z) a, false))
    (some ((Box.point o).grow (up a)))

/-- The box many shells and offsets start from. -/
def bench10 : Solid := block o (vec 10 8 6)
/-- A flat face looking straight up. -/
def top : Surf → Bool
  | .plane n _ => n.x.isZero && n.y.isZero && n.z.sign > 0
  | _ => false
def smallCube (z : Surd) : Solid := block (vec 0 0 z) (vec 0.0015 0.0015 (0.0015 + z))
def smallPost (x r z : Surd) : Solid := drill x 0 r z (0.0015 + z)
/-- The upper half ball of radius 5 shelled outward, open at its dome: its flat, grown under it. -/
def hemisphereOut (t : Surd) : Res Solid := do
  let half := ball o 5 ∩ halfSpace (-zAxis) 0
  return (← half.sharply t fun s => s.kind = "sphere") \ half
/-- Every point from 8 to 12 about the z axis, 1 up and down, from 0° round to 60°. -/
def ringSector : Solid := (revolve [(8, -1), (12, -1), (12, 1), (8, 1)]).sector (ratio 1 2) (root 3 / 2)
/-- What a mill about an upright line 10 out leaves in the ring sector as it turns in from before
0° and stops at 30°: `turned`, its section turned, up to there, and beyond it the half of the mill
(drawn about the z axis) that leads. -/
def swungTo30 (turned mill : Solid) : Res Solid := do
  let (c, s) := degrees 30
  let on := vec (-s) c 0
  return (turned ∩ halfSpace on 0) ∪ ((← mill.moved (vec (10 * c) (10 * s) 0)) ∩ halfSpace (-on) 0)
/-- The spheroid of radius `a` about the z axis and `c` up and down it. -/
def spheroid (a c : Surd) : Solid :=
  let r := up a
  prim [(.quad o zAxis (a * a) 0 (-(a * a) / (c * c)), false)] (some ⟨(-r, -r, -(up c)), (r, r, up c)⟩)

/-- The L-shaped plate 20 by 15, its legs 5 wide. -/
def lBlock (h : Surd) : Solid := extrude [(0, 0), (20, 0), (20, 5), (5, 5), (5, 15), (0, 15)] 0 h
/-- The L-shaped block open at its step: 20 high, its outline cut back to x ≥ 15 above y = 5. -/
def stepBlock : Solid := (block o (vec 20 20 20)).diff (halfSpace (vec 1 0 0) 15 ∩ halfSpace (vec 0 (-1) 0) (-5))
/-- The square plate from -s to s, h high, drilled through. -/
def drilled (s h r : Surd) : Solid := block (vec (-s) (-s) 0) (vec s s h) \ drill 0 0 r (-1) (h + 1)
def plus : List P2 := [(3, 0), (6, 0), (6, 3), (9, 3), (9, 6), (6, 6), (6, 9), (3, 9), (3, 6), (0, 6), (0, 3), (3, 3)]
def dumbbell : Solid :=
  extrude [(0, 0), (10, 0), (10, 4), (14, 4), (14, 0), (24, 0), (24, 10), (14, 10), (14, 6), (10, 6), (10, 10), (0, 10)] 0 6
/-- A turned outline with its corners rounded. -/
def turnedRound (l : List (P2 × Surd)) : Res Solid := do let (s, legs) ← rounding l; revolvePath s legs
/-- An upright outline with its corners rounded. -/
def drawnRound (l : List (P2 × Surd)) (lo hi : Surd) : Res Solid := do let (s, legs) ← rounding l; return extrudePath s legs lo hi
def window (lo hi : Surd) : Res Solid := drawnRound [((-10, -7), 2), ((10, -7), 2), ((10, 7), 2), ((-10, 7), 2)] lo hi
def tray : Res Solid := drawnRound [((0, 0), 2), ((20, 0), 2), ((20, 14), 2), ((0, 14), 2)] 0 10
def roundedFrustum (foot head : Surd) : Res Solid := turnedRound [((0, 0), 0), ((6, 0), foot), ((3, 6), head), ((0, 6), 0)]
def puck (foot head : Surd) : Res Solid := turnedRound [((0, 0), 0), ((6, 0), foot), ((6, 10), head), ((0, 10), 0)]
def turnedPost (r : Surd) : Res Solid := turnedRound [((0, 0), 0), ((5, 0), 0), ((5, 6), r), ((2, 10), 0), ((0, 10), 0)]
def coneBoss (r : Surd) : Res Solid :=
  turnedRound [((0, -2), 0), ((8, -2), 0), ((8, 0), 0), ((4, 0), r), ((1, 6), 0), ((0, 6), 0)]
/-- A cup's inside: its floor, its bend of radius r about a circle of radius R, its wall up to h. -/
def cup (R r h : Surd) : Res Solid := turnedRound [((0, 0), 0), ((R + r, 0), r), ((R + r, h), 0), ((0, h), 0)]
/-- The plate with a ball standing out of it, filleted to radius r. -/
def ballOnPlate (r : Surd) : Res Solid := do
  -- The fillet's centre is r over the plate and 3 + r from the ball's, (0, 1).
  let x ← rootOf "the fillet's centre" ((3 + r) * (3 + r) - (r - 1) * (r - 1))
  let k := 3 / (3 + r)
  revolvePath (0, -2) [.to (8, -2), .to (8, 0), .to (x, 0), .arc (x, r) false (x * k, 1 + (r - 1) * k), .arc (0, 1) true (0, 4)]
def ballTipped : Res Solid :=
  let t := root 5
  revolvePath (0, 0) [.to (6, 0), .to (2 / t, 12 - 4 / t), .arc (0, 12 - t) true (0, 13 - t)]
def roundedHemisphere : Res Solid :=
  let x := root 15
  revolvePath (0, 0) [.to (x, 0), .arc (x, 1) true (5 * x / 4, 1.25), .arc (0, 0) true (0, 5)]
/-- A solid whose floor, bend and wall are the bent flange's sheet. -/
def flange : Res Solid := do
  (extrudePath (-10, 0) [.to (0, 0), .arc (0, 2) true (2, 2), .to (2, 12), .to (-10, 12)] (-8) 0).upright
def flangeSheet (s : Surf) : Bool := s.kind = "cylinder" || facing (-zAxis) 0 s || facing (vec 1 0 0) 2 s

/-! Edges and faces picked. -/
abbrev Faces := Surf → Bool
/-- The faces two pickings take together. -/
infixl:60 " +++ " => fun (f g : Faces) => (fun s => f s || g s : Faces)
/-- The faces in a plane, whichever way out. -/
def lying (n : P3) (d : Surd) : Faces := fun s => ((Surf.plane n d).same s).isSome
def atHeight (z : Surd) : P3 → Bool := fun p => p.z = z
def planes : Faces := fun s => s.kind = "plane"
def cylinders : Faces := fun s => s.kind = "cylinder"
def cones : Faces := fun s => s.kind = "cone"
def tori : Faces := fun s => s.kind = "torus"
def smallTori (r : Surd) : Faces := fun s => match s with | .torus _ _ _ r' => r' = r | _ => false
def rounds : Faces := fun s => s.kind = "cylinder" || s.kind = "sphere"
/-- The four upright flat sides and any others. -/
def upright : Faces := fun s => match s with | .plane n _ => n.z.isZero | _ => false
/-- A bevel by a distance and an angle in degrees. -/
def bevel (d : Surd) (angle : Rat) : Bevel := let (c, s) := degrees angle; .angle d c s
/-- The faces `pick` takes leaned inward by an angle as they rise from a level. -/
def lean (pick : Faces) (level : Surd) (angle : Rat) (s : Solid) : Res Solid :=
  let (c, t) := degrees angle; s.drafted pick zAxis level c t
def without (pick : Faces) : Surf → Res (Option Surf) := fun s => .ok (if pick s then none else some s)
/-- One flat face moved out by a distance. -/
def moving (n : P3) (d by_ : Surd) : Surf → Res (Option Surf) := fun s =>
  .ok (some (if ((Surf.plane n d).same s).isSome then .plane n (d + by_) else s))
def widening (by_ : Surd) : Surf → Res (Option Surf) := fun s => if cylinders s then Surf.out s by_ else .ok (some s)
def onHole (p : P3) : Bool := (p.x - 10) * (p.x - 10) + (p.y - 5) * (p.y - 5) = 4

def hemisphere : Solid := ball o 5 ∩ halfSpace (-zAxis) 0
/-- The ball in its seat, the concave edge between them bevelled from the seat. -/
def conicalSeat (d : Surd) (angle : Rat) : Res Solid :=
  (revolve [(0, -6), (8, -6), (8, 5), (0, 1)] ∪ ball o 5).bevelled (fun p => p.x * p.x + p.y * p.y = 16 && p.z = 3) cones (bevel d angle)
def ballRim (d : Surd) (angle : Rat) : Res Solid :=
  (drill 0 0 8 (-6) 0 ∪ ball o 5).bevelled (fun p => p.x * p.x + p.y * p.y = 25) planes (bevel d angle)
def cappedFrustum (d : Surd) (angle : Rat) : Res Solid :=
  (revolve [(0, 0), (2, 0), (4, 3), (0, 3)] ∪ (ball o 5 ∩ halfSpace (-zAxis) (-3))).bevelled (atHeight 3) cones (bevel d angle)
/-- The part of a ball of radius 5 in a cone from its centre, its rim bevelled from the cone. -/
def ballSector (tan2 d : Surd) (angle : Rat) : Res Solid :=
  (ball o 5 ∩ prim [(.cone o zAxis tan2, false)] none).bevelled (fun _ => true) cones (bevel d angle)
def knifeGroove : Solid := block o (vec 10 10 30) \ Solid.cylinder (vec 5 (-1) 30) (vec 5 11 30) 5
/-- The L of the xz plane drawn along y. -/
def insideL : Solid := block o (vec 10 10 3) ∪ block o (vec 3 10 10)
def domedPost : Res Solid :=
  -- The round's centre is 3 from the axis and 4 from the ball's.
  let h := root 7
  revolvePath (0, 0) [.to (4, 0), .to (4, 3 + h), .arc (3, 3 + h) true (3.75, 3 + 1.25 * h), .arc (0, 3) true (0, 8)]
def doubleFrustum : Res Solid := turnedRound [((0, 0), 0), ((3, 0), 0), ((5, 4), 1), ((2, 8), 0), ((0, 8), 0)]
def halfRing (both : Bool) : Res Solid :=
  (ring o zAxis 6 2 ∩ halfSpace (-zAxis) 0).filleted (fun p => p.x * p.x + p.y * p.y = 64 || both && p.x * p.x + p.y * p.y = 16) 0.5

end Bench
