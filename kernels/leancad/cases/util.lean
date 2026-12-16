/-
Shapes more than one case starts from.
-/
import LeanKernel
import LeanKernel.Ellipsoid
import LeanKernel.Bodies
import LeanKernel.Pipe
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

/-! Sheets. -/
/-- Every point between two heights. -/
def slice (lo hi : Surd) : Solid := halfSpace (-zAxis) (-lo) ∩ halfSpace zAxis hi
def halfPipe : Sheet := ⟨drill 0 0 5 (-1) 11, slice 0 10 ∩ halfSpace (vec 0 (-1) 0) 0⟩
/-- The floor and the wall from the crease along y. -/
def bracket : Sheet := ⟨halfSpace (-zAxis) 0 ∩ halfSpace (vec (-1) 0 0) 0, block (vec (-1) 0 (-1)) (vec 10 8 10)⟩
/-- The floor and the walls, run on past the open top. -/
def openBox : Sheet := ⟨block o (vec 10 10 11), slice (-1) 10⟩
def openCup (R r h : Surd) : Res Sheet := do return ⟨← cup R r (h + 1), slice (-1) h⟩
/-- The floor, the bend and the wall, run on past their ends. -/
def flange : Res Sheet := do
  let bent ← (extrudePath (-11, 0) [.to (0, 0), .arc (0, 2) true (2, 2), .to (2, 13), .to (-11, 13)] (-9) 1).upright
  return ⟨bent, block (vec (-10) 0 (-1)) (vec 3 8 12)⟩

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

/-- The ellipsoid 6, 4 and 3 along x, y and z. -/
def egg : Solid := prim [(.egg o (vec 6 0 0) (vec 0 4 0) (vec 0 0 3), false)] (some ⟨(-6, -4, -3), (6, 4, 3)⟩)
/-- The round drum under the saddle z = 10 + xy / 8, its patch over x and y from -10 to 10. -/
def saddleDrum : Solid :=
  drill 0 0 8 0 15 ∩ prim [(.saddle (vec 0 0 10) (vec 10 0 0) (vec 0 10 0) (vec 0 0 12.5), false)] none


/-- An outline's legs with each arc taken the shorter way round, whichever it was said to go. -/
def shorter (start : P2) (legs : List Leg) : List Leg :=
  (legs.foldl (init := (start, ([] : List Leg))) fun (a, l) g => match g with
    | .to p => (p, .to p :: l)
    | .bend b w p => (p, .bend b w p :: l)
    | .arc c _ p => (p, .arc c (((a.1 - c.1) * (p.2 - c.2) - (a.2 - c.2) * (p.1 - c.1)).sign > 0) p :: l)).2.reverse
def outlined (start : P2) (legs : List Leg) (lo hi : Surd) : Solid := extrudePath start (shorter start legs) lo hi
/-- Drawn in y and z, and out along x; and in x and z, and out along y. -/
def onYZ (s : Solid) : Res Solid := s.placed o (vec 0 1 0) (vec 0 0 1) (vec 1 0 0)
def onXZ (s : Solid) : Res Solid := s.placed o (vec 1 0 0) (vec 0 0 1) (vec 0 1 0)
/-- A hole of radius `r` from `p` along the unit vector `a`, its point of 118° from `deep` on. -/
def pointed (p a : P3) (r lead deep : Surd) : Solid :=
  let q := p + a.smul deep
  Solid.cylinder (p - a.smul lead) q r ∪ frustum q (q + a.smul (r / tanDeg 59)) r 0

/-! The bent sheet both enclosures are of. -/
/-- Two feet at `z0`, a wall up from each and a deck across: the bends' middles and the ends along y, the sheet's thickness
and inside radius, and its ends along x. -/
def hatSection (y0 y1 y2 y3 y4 y5 z0 deck T R lo hi : Surd) : Solid :=
  let Q := R + T; let z1 := z0 + Q; let z2 := deck - R
  outlined (y0, z0) [.to (y1, z0), .arc (y1, z1) true (y1 + Q, z1), .to (y1 + Q, z2), .arc (y2, z2) true (y2, deck), .to (y3, deck),
    .arc (y3, z2) true (y3 + R, z2), .to (y3 + R, z1), .arc (y4, z1) true (y4, z0), .to (y5, z0), .to (y5, z0 + T), .to (y4, z0 + T),
    .arc (y4, z1) true (y4 - R, z1), .to (y4 - R, z2), .arc (y3, z2) true (y3, deck + T), .to (y2, deck + T), .arc (y2, z2) true (y2 - Q, z2),
    .to (y2 - Q, z1), .arc (y1, z1) true (y1, z0 + T), .to (y0, z0 + T), .to (y0, z0)] lo hi
/-- What rounds the corner of a notch's side `x` with an edge `y`: the foot lies to the `s` of the one and the `t` of the other. -/
def mouthRound (x y s t R : Surd) : Solid :=
  let c : P2 := (x + s * R, y + t * R)
  outlined (c.1, y) [.arc c true (x, c.2), .to (x - s * 2, c.2), .to (x - s * 2, y - t * 2), .to (c.1, y - t * 2), .to (c.1, y)] (-5) 5
/-- The bend of 45° about the line through `(cx, top)` along y, and the plate on from it up the slope, its far corners rounded to `r`,
with holes square to it. -/
def leaningTab (cx top T R a b length r : Surd) (holes : List (P3 × Surd)) : Res Solid := do
  let h := root 2 / 2; let Q := R + T
  let knee ← onXZ (outlined (cx - Q, top) [.to (cx - R, top), .arc (cx, top) true (cx - R * h, top + R * h), .to (cx - Q * h, top + Q * h),
    .arc (cx, top) true (cx - Q, top)] a b)
  let n := vec (-h) 0 h
  let plate ← (outlined (0, a) [.to (length - r, a), .arc (length - r, a + r) true (length, a + r), .to (length, b - r),
    .arc (length - r, b - r) true (length - r, b), .to (0, b), .to (0, a)] 0 T).placed (vec (cx - R * h) 0 (top + R * h)) (vec h 0 h) (vec 0 1 0) n
  return knee ∪ cuts plate (holes.map fun (p, r) => Solid.cylinder (p - n.smul 6) (p + n.smul 6) r)

/-! Sheets of any kind, in floating point. -/
open Net (Pt Shape Skin Frame Path rolled)
open scoped FloatConst

def pt (x y z : Float) : Pt := ⟨x, y, z⟩
/-- A block under a spline over the places `xs` and `ys`, at these heights. -/
def domeNet (xs ys : Array Float) (z : Array (Array Float)) : Array (Array Pt) :=
  xs.mapIdx fun i x => ys.mapIdx fun j y => pt x y (z[i]!)[j]!
def evenly (a b : Float) (n : Nat) : Array Float := (Array.range (n + 1)).map fun i => a + (b - a) * i.real / n.real
def bezierDome : Array (Array Skin) :=
  Net.splineNet 3 3 (Net.clamped 3) (Net.clamped 3) (domeNet (evenly 0 20 3) (evenly 0 20 3) #[#[4, 6, 7, 5], #[6, 14, 12, 7], #[5, 13, 16, 8], #[3, 6, 8, 6]])
/-- A row of curves drawn straight up, with flat ends. -/
def prism (l : Array Path) (c : Pt) (h : Float) : Shape :=
  Net.carried #[fun t => { o := pt 0 0 (h * t) }] l c
/-- The place on a path in a plane square to `z`, its first way to the right. -/
def along (f : Path) (n : Pt) (t : Float) : Frame :=
  let d := (f (t + 1e-4) - f (t - 1e-4)).smul 8 - (f (t + 2e-4) - f (t - 2e-4))
  let d := d.unit
  let y := (n - d.smul (n.dot d)).unit
  ⟨f t, d.cross y, y, d⟩
/-- A way cut in so many parts, each over the whole of 0 to 1. -/
def parts (n : Nat) (f : Float → Frame) : Array (Float → Frame) :=
  (Array.range n).map fun i t => f ((i.real + t) / n.real)
def halves := parts 2
/-- The place on a helix at an angle, square to it: out from the axis, and along. -/
def helix (r rise a : Float) : Frame :=
  let k := rise / (2 * Net.pi)
  let x := pt a.cos a.sin 0; let z := (pt (-r * a.sin) (r * a.cos) k).unit
  ⟨pt (r * a.cos) (r * a.sin) (k * a), x, z.cross x, z⟩
/-- All that is between a square of side `40 k` and a disc of radius `15 k` level above its middle, `30 k` up: walls from the square's
sides to where the disc is nearest to them, and at the corners leaning cones. -/
def squareToRound (k : Surd) : Solid :=
  let turn := fun (p : P3) => vec (-p.y) p.x p.z
  let half := fun (p q r s : P3) => let n := (q - p).cross (r - p); ((.plane n (n.dot p), decide ((n.dot (s - p)).sign > 0)) : Surf × Bool)
  let o := vec 0 0 0
  let up := vec 0 0 (30 * k)
  let round := fun (a : P3) => (a, turn a, turn (turn a), turn (turn (turn a)))
  let (a, b, c, d) := round (vec (20 * k) (20 * k) 0)
  let (p, q, r, s) := round (up + vec (15 * k) 0 0)
  let level := [((.plane (vec 0 0 1) (30 * k), false) : Surf × Bool), (.plane (vec 0 0 1) 0, true)]
  let frame := prim ([half d a p o, half a b q o, half b c r o, half c d s o] ++ level) (some ⟨(-up' k, -up' k, 0), (up' k, up' k, up' k)⟩)
  -- (At each corner what is beyond its two places on the disc, but for the cone.)
  let cut := fun (a p q : P3) => let (s, f) := half a p q up
    prim [(s, !f)] none \ prim [(.horn a (p - up) (q - up) (up - a), false)] none
  frame \ (cut a p q ∪ cut b q r ∪ cut c r s ∪ cut d s p)
where up' (k : Surd) : Rat := (Iv.ofSurd (40 * k)).hi
/-- A square at the foot drawn into a circle: what goes furthest out either way of the one is joined to what does of the other. -/
def transition (k : Float) : Res Shape :=
  Net.loft {} (Net.outline #[(20 * k, 20 * k), (-20 * k, 20 * k), (-20 * k, -20 * k), (20 * k, -20 * k)])
    ((Array.range 4).map fun (i : Nat) => Net.Turned.arc (0, 0) (15 * k) (Net.pi / 2 * i.real) (Net.pi / 2 * (i + 1).real)) (30 * k) (inStep := false)
/-- Level rectangles with a corner on this curve and the others on its images. -/
def onGuides (l : Array Pt) : Shape :=
  Net.guided ((#[(1.0, 1.0), (-1, 1), (-1, -1), (1, -1)] : Array (Float × Float)).map fun ((a, b) : Float × Float) =>
    ((fun t => let p := Net.bez l t; pt (a * p.x) (b * p.y) p.z) : Path))
/-- The block under the bicubic dome. -/
def domeBlock : Shape := Net.below bezierDome 0
/-- The least of a function from 0 to 1: the least place of many, and then about it. -/
def leastOf (f : Float → Float) (n : Nat := 64) : Float := Id.run do
  let l := (Array.range (n + 1)).map fun i => f (i.real / n.real)
  let mut best := 1e300
  for i in [0:n + 1] do
    if l[i]! ≤ l[i - 1]! && l[i]! ≤ l[min n (i + 1)]! then
      best := min best (f (lowest f ((i - 1).real / n.real) ((min n (i + 1)).real / n.real)))
  return best
/-- The frame the tilted cases are turned to. -/
def tilted : Frame := ⟨pt 0 0 0, (pt 2 (-2) 1).smul (1 / 3), (pt 2 1 (-2)).smul (1 / 3), (pt 1 2 2).smul (1 / 3)⟩
/-- A shape in a frame's own numbers, as it is there. -/
def inFrame (f : Frame) (s : Shape) : Shape :=
  ⟨s.skins.map fun k => ⟨fun u v => f.put (k.at_ u v), k.form.map f.put⟩, fun p => s.side (f.back p), s.plain⟩
def degF (a : Float) : Float := a * Net.pi / 180
/-- The rod of radius 5 with what a tool draws on a screw up it taken away. -/
def threaded (rise a b : Float) (tool : Shape) (clear : Bool := true) : Shape :=
  Net.rod (pt 0 0 0) (pt 0 0 20) 5 \ ({ rise, start := degF a, stop := degF b } : Net.Screw).sweep tool clear
def tightHelix (k : Float) (f : Frame) : Shape :=
  inFrame f (({ rise := 3 * k, start := 0, stop := 4 * Net.pi } : Net.Screw).sweep (Net.ball (pt (1.5 * k) 0 0) (2 * k)))
def tunnel (k : Float) (f : Frame) : Shape :=
  inFrame f (Net.rod (pt 0 0 0) (pt 0 0 (20 * k)) (5 * k) \
    ({ rise := 4 * k, start := 0, stop := 4 * Net.pi } : Net.Screw).sweep (Net.box (pt (2.5 * k) (-0.5 * k) (2 * k)) (pt (3.5 * k) (0.5 * k) (3 * k))))
def groundTorus (f : Frame) : Shape :=
  let h := (2 * Net.pi * 5.5 / 30).atan
  let g := Frame.along (pt 11.5 0 0) (pt 0 h.cos (-h.sin))
  inFrame f (threaded 30 (-108) 348 (Net.turned g ((Array.range 2).map fun k => .arc (6, 0) 2 (Net.pi * k.real) (Net.pi * (k.real + 1)))))
/-- The block that is part of a ring about the z axis, `h` either way: its section turned from one angle on by another. -/
def ringPart (h from_ wide : Float) : Shape :=
  let a := degF from_
  Net.turnedThrough { x := pt a.cos a.sin 0, y := pt (-a.sin) a.cos 0 } (Net.outline #[(8, -h), (12, -h), (12, h), (8, h)]) (degF wide)
/-- What a cutter draws on a screw about the z axis that far either way. -/
def milled (rise a : Float) (tool : Shape) : Shape :=
  ({ rise, start := -(degF a), stop := degF a } : Net.Screw).sweep tool true
def splineBar (k : Float) : Shape :=
  let l := Net.closedSpans 3 (#[(3.5, 0), (4.5, -1.5), (8, -1.5), (12, -1), (12, 1), (8, 1.5), (4.5, 1.5)].map fun (x, z) => pt (x * k) (z * k) 0)
  let bar := Net.drawnUp ⟨pt 0 (-8 * k) 0, pt 1 0 0, pt 0 0 1, pt 0 1 0⟩ l (16 * k) (pt (8 * k) 0 0)
  Net.rod (pt 0 0 0) (pt 0 0 (20 * k)) (5 * k) \ ({ rise := 6 * k, start := degF (-90), stop := degF 1350 } : Net.Screw).sweep bar true

/-- How far a point is outside the spheroid, below zero within. -/
def spheroidFar (a c : Float) (p : Pt) : Float :=
  let x := (p.x * p.x + p.y * p.y).sqrt
  let d := leastOf fun t => let t := Net.pi * (t - 0.5); let q := pt (a * t.cos - x) 0 (c * t.sin - p.z); q.len
  if x * x / (a * a) + p.z * p.z / (c * c) < 1 then -d else d
/-- An ellipse about the z axis, in quarters. -/
def oval (a b : Float) : Array Path := (Array.range 4).map fun k t =>
  let t := Net.pi / 2 * (k.real + t); pt (a * t.cos) (b * t.sin) 0
def atZ (z : Float) (f : Path) : Path := fun t => f t + pt 0 0 z
/-- Walls from each of some rows of curves to the next, and flat ends, seen whole from the axis. -/
def stacked (rows : Array (Array Path)) (c : Pt := pt 0 0 0) : Shape :=
  let mid := fun (l : Array Path) => pt c.x c.y (l[0]! 0).z
  ⟨(Array.range (rows.size - 1)).flatMap (fun i => (rows[i]!).zipWith (fun f g => Net.ruled f g) rows[i + 1]!) ++
    Net.lid (mid rows[0]!) rows[0]! ++ Net.lid (mid rows.back!) rows.back!, fun _ => 1, true⟩
/-- How far a place is outside an ellipse about the axis, below zero within. -/
def ovalFar (a b : Float) (p : Pt) : Float := spheroidFar a b (pt (p.x.abs) 0 p.y)
/-- A cylinder about the z axis with its upper rim rounded by a quarter of an ellipse, `a` in across the top and `b` down. -/
def pin (r h a b : Float) : Shape :=
  (Net.rod (pt 0 0 0) (pt 0 0 h) r).blended (·.z > 0.99 * h) (fun _ => a) (fun _ => b) (.conic (0.5 : Float).sqrt) (first := (·.z > 0.5))
/-- The half of the cylinder of radius 5 where `x ≥ 0`, 6 high. -/
def halfDrum : Shape := Net.rod (pt 0 0 0) (pt 0 0 6) 5 ∩ Net.halfSpace (pt 0 0 3) (pt (-1) 0 0) 40
/-- From 1 at `(0, -5)` to 2 at `(0, 5)`, evenly round. -/
def growing (p : Pt) : Float := 1.5 + Float.atan2 p.y p.x / Net.pi
def bean : Array Path := Net.closedSpans 3 (#[(-10.0, -5.0), (0, -7), (10, -5), (12, 4), (4, 7), (0, 3), (-4, 7), (-12, 4)].map fun (x, y) => pt x y 0)

/-- A frame whose sections are drawn in `(x, z)`, and go along `y` up to `l`. -/
def sideways (l : Float) : Frame := ⟨pt 0 l 0, pt 1 0 0, pt 0 0 1, pt 0 (-1) 0⟩
/-- A closed row of curves, seen whole from the axis, drawn up from one height to another. -/
def standing (l : Array Path) (z0 z1 : Float) : Shape :=
  Net.closed (Net.carried #[fun t => { o := pt 0 0 (z0 + (z1 - z0) * t) }] l).skins
/-- All that is below a height, its sheet that far each way. (Its middle is off the axis, where other sheets begin.) -/
def floorAt (z reach : Float) : Shape := Net.halfSpace (pt 0.0123 0.0217 z) (pt 0 0 1) reach
/-- A convex body's faces, each with its way out. -/
def outward (faces : Array (Array Pt)) : Array (Array Pt × Pt) :=
  let all := faces.flatten
  let m := (all.foldl (· + ·) (pt 0 0 0)).smul (1 / all.size.real)
  faces.map fun l => let n := ((l[1]! - l[0]!).cross (l[2]! - l[0]!)).unit; (l, if n.dot (l[0]! - m) > 0 then n else -n)
/-- How far a place is from a convex body by those, below zero within. -/
def farFrom (planes : Array (Array Pt × Pt)) (p : Pt) : Float := Id.run do
  let deep := planes.foldl (fun d (l, n) => max d ((p - l[0]!).dot n)) (-1e300)
  if deep ≤ 0 then return deep
  let mut best := 1e300
  for (l, n) in planes do
    let d := (p - l[0]!).dot n
    let q := p - n.smul d
    let k := l.size
    let mut left := true; let mut right := true
    for i in [0:k] do
      let a := l[i]!; let w := l[(i + 1) % k]! - a
      if (w.cross (q - a)).dot n < 0 then left := false else right := false
      let t := max 0 (min 1 ((p - a).dot w / w.dot w))
      best := min best (p - (a + w.smul t)).len
    if left || right then best := min best d.abs
  return best
/-- A block that leans in by `lean` for each of its height, shrunk by `r` and grown again: half sides at its foot. -/
def leaningBlock (a b h lean r : Float) : Shape :=
  let k := r * (1 + lean * lean).sqrt
  let ring := fun (z : Float) => (#[(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)] : Array (Float × Float)).map fun ((x, y) : Float × Float) =>
    pt (x * (a - lean * z - k)) (y * (b - lean * z - k)) z
  (Net.between (ring r) (ring (h - r))).offset r

/-- The block from the floor up to a patch, over a part of the patch's numbers, up to their ends. -/
def blockUnder (net : Array (Array Pt)) (u0 v0 : Float) : Shape :=
  Net.below #[#[(Net.bezier net).over u0 v0 1 1]] 0
/-- Poles in rows straight along y from 0 to 1, a tenth higher there. -/
def ridge (xs zs : Array Float) : Array (Array Pt) := xs.zipWith (fun x z => #[pt x 0 z, pt x 1 (z + 0.1)]) zs
/-- A right-handed thread's ridge about the z axis between two radii: its middle at height `z0` over the x axis, `half r`
to each side of it along the axis at a radius; drawn over some half turns from the `from_`th. -/
def threadRidge (pitch ra rb z0 : Float) (half : Float → Float) (from_ : Int) (turns : Nat) : Shape :=
  let start := Net.pi * Float.ofInt from_
  ({ rise := pitch, start, stop := start + Net.pi * turns.real } : Net.Screw).thread
    (Net.outline #[(ra, z0 - half ra), (rb, z0 - half rb), (rb, z0 + half rb), (ra, z0 + half ra)])
/-- Turned about the z axis from an outline in `(r, z)`. -/
def lathed (l : Array (Float × Float)) : Shape := Net.turned {} (Net.outline l)

/-! ### Bodies carried along -/

def sCurve : Path := Net.bez #[pt 0 0 0, pt 10 0 0, pt 20 20 0, pt 30 20 0]
/-- The frame that rides along a level curve: its first way the curve's, its third up. -/
def ride (f : Path) (t : Float) : Frame :=
  let x := (f.rate t).unit; ⟨f t, x, pt (-x.y) x.x 0, pt 0 0 1⟩
def splineBlock : Shape := Net.box (pt (-6) (-6) (-8)) (pt 36 26 0)
/-- The bevel gear's blank less what a straight-sided tooth passes through: the tooth turned by `phi` about the gear's axis,
carried round the pinion's, the line through `o` along x, that many degrees either way as the gear turns `ratio` as far. -/
def bevelCut (o : Pt) (phi ratio far : Float) : Shape :=
  let k := (5 : Float).sqrt; let g := (pt 2 0 1).smul (1 / k); let d := (pt (-1) 0 2).smul (1 / k)
  let s := 15 * k; let i := s - 10
  let at_ := fun (s u : Float) => let p := g.smul s + d.smul u; (p.x, p.z)
  -- (Its sheets meet away from the space.)
  let blank := Net.turned {} (Net.outline #[at_ s (-2), at_ s 6, at_ i 6, at_ i (-2 * i / s)]) { x := pt 0 1 0, y := pt (-1) 0 0 }
  let corner := fun (s' : Float) ((u, e) : Float × Float) =>
    Net.Motion.turn (pt 0 0 0) (pt 0 0 1) phi ((g.smul s + d.smul u + pt 0 (e * (Net.pi / 2 - u * (degF 20).tan)) 0).smul (s' / s))
  let l := #[(2.5, 1.0), (2.5, -1), (-2.5, -1), (-2.5, 1)]
  let tooth := Net.between (l.map (corner (s + 2))) (l.map (corner (s - 12)))
  let a := degF far
  let m := (Net.Motion.turning o (pt 1 0 0) (-a) a).andThen (Net.Motion.turning (pt 0 0 0) (pt 0 0 1) (-a * ratio) (a * ratio))
  blank \ m.drawn tooth #[] 2 true

/-- The tumbling tori: turned by `k t` about one line and then by `s t` about another. -/
def tumble (k s : Float) (o u : Pt) (a b : Float) : Net.Motion :=
  (Net.Motion.turning (pt 2 0 0) (pt 0 0 1) (degF (k * a)) (degF (k * b))).andThen (Net.Motion.turning o u (degF (s * a)) (degF (s * b)))
def tumbler (x z r : Float) : Shape :=
  let o := pt x 0 z
  Net.turned { o } ((Array.range 4).map fun k => .arc (1, 0) r (Net.pi * (k.real / 2 + 0.13)) (Net.pi * (k.real / 2 + 0.63))) (Frame.along o (pt 0 0 1))
def spunCone (k : Float) : Shape :=
  let w := pt (degF 30).cos 0 (degF 30).sin
  ({ rise := 0, start := 0, stop := degF 150 } : Net.Screw).sweep
    (Net.turned (Frame.along (w.smul (-2 * k)) w) (Net.outline #[(0, 0), (7 * k * (degF 25).tan, 7 * k), (0, 7 * k)]))
/-- A mill of radius 2 and length `h` with its end's corner rounded to 0.5, from its end's middle up. -/
def bullNose (f : Frame) (h : Float) : Shape :=
  Net.turned f #[.line (0, 0) (1.5, 0), .arc (1.5, 0.5) 0.5 (-Net.pi / 2) 0, .line (2, 0.5) (2, h), .line (2, h) (0, h)]
/-- The second line by its two angles and its height. -/
def leaningLine (l a h : Float) : Pt × Pt :=
  let (l, a) := (degF l, degF a); (pt 0 (h * l.cos) (h * l.sin), pt a.cos (a.sin * l.cos) (a.sin * l.sin))

/-- The circle of radius `R` about a frame's third way, from a tenth of it on. -/
def ringAt (f : Frame) (R : Float) : Path := fun u => let a := 2 * Net.pi * (0.1 + u); f.at_ (R * a.cos) (R * a.sin) 0
def tumbled (k s : Float) (o u : Pt) (a b : Float) (x z r : Float) (times : Nat) : Shape :=
  let m := tumble k s o u a b
  m.drawn (tumbler x z r) (m.tube (ringAt (Frame.along (pt x 0 z) (pt 0 0 1)) 1) r times) times

def crossed (s : Float) : Shape :=
  let (o, u) := leaningLine 45 20 0.7071
  tumbled 0.7 s o u (-100) 100 3 2 0.22 3
def pushedRing (lean : Float) : Shape :=
  let a := pt (degF lean).sin 0 (degF lean).cos
  let f := Frame.along (pt 0 0 4) a
  let m := Net.Motion.slide (pt 0 0 (-8))
  let ring := Net.turned { o := pt 0 0 4, x := pt a.z 0 (-a.x), y := pt 0 1 0, z := a } ((Array.range 4).map fun k => .arc (3, 0) 1 (Net.pi * (k.real / 2 + 0.13)) (Net.pi * (k.real / 2 + 0.63))) f
  Net.box (pt (-8) (-8) (-8)) (pt 8 8 0) \ m.drawn ring (m.tube (ringAt f 3) 1 1) 1
/-- The rack's pitch line rolled on a circle of radius 20 about the y axis, 60° either way. -/
def rolling : Net.Motion :=
  let y := pt 0 1 0
  -- As placed the line touches at (20, 0, 0); turned by `a`, it has been slid back by as much of it as the circle.
  let a := fun (t : Float) => Net.pi / 3 * (2 * t - 1)
  ⟨fun t p => Net.Motion.turn (pt 0 0 0) y (a t) (p + pt 0 0 (20 * a t)), fun t p => Net.Motion.turn (pt 0 0 0) y (-a t) p - pt 0 0 (20 * a t)⟩
def plusTool : Shape :=
  Net.extruded {} (Net.outline #[(30, -4), (30, 4), (4, 4), (4, 30), (-4, 30), (-4, 4), (-30, 4), (-30, -4), (-4, -4), (-4, -30), (4, -30), (4, -4)]) (-10) 0

/-! ### A worm and the gears it cuts -/

/-- A worm's thread on the line through `(0, y, z)` along x from `x0` to `x1`, of module 2 and one start: 2.5 out and in
from its pitch cone, of radius `r0` at x = 0 and wider by `k` for each length along, its sides 20° from square to the axis. -/
def worm (y z r0 k x0 x1 : Float) : Net.Thread :=
  let corner := fun (u side : Float) => let x := side * (Net.pi / 2 - u * (degF 20).tan); (r0 + k * x + u, x)
  { frame := { o := pt 0 y z, x := pt 0 1 0, y := pt 0 0 1, z := pt 1 0 0 }
    outline := Net.outline #[corner 2.5 1, corner (-2.5) 1, corner (-2.5) (-1), corner 2.5 (-1)]
    rise := 2 * Net.pi, widen := k, start := x0, stop := x1 }
/-- One turn of the worm seen from its gear: turned about its own axis, and then a 30th as far back about the gear's, z. -/
def mesh (y z : Float) : Net.Motion :=
  (Net.Motion.turning (pt 0 y z) (pt 1 0 0) 0 (2 * Net.pi)).andThen (Net.Motion.turning (pt 0 0 0) (pt 0 0 1) 0 (-2 * Net.pi / 30))
/-! What is swept, and how. -/
/-- A turn about the z axis, in degrees. -/
def swing (a b : Float) : Net.Motion := Net.Motion.turning (pt 0 0 0) (pt 0 0 1) (degF a) (degF b)
/-- A ring of a tube of radius `r`, its middle `R` from the axis through `o` along `z`. -/
def donut (o z : Pt) (R r : Float) : Shape :=
  Net.turned (Frame.along o z) ((Array.range 2).map fun k => .arc (R, 0) r (Net.pi * k.real) (Net.pi * (k.real + 1)))
/-- A row of poles `(r, z)` with its degree and knots, turned about the z axis through a place as a spline: round by
the nine poles of a circle. -/
def turnedSpline (c : P3) (d : Nat) (ks : Array Rat) (l : Array (P2 × Surd)) : Spline :=
  let h := root 2 / 2
  let round : Array (P2 × Surd) := #[((1, 0), 1), ((1, 1), h), ((0, 1), 1), ((-1, 1), h), ((-1, 0), 1), ((-1, -1), h), ((0, -1), 1), ((1, -1), h), ((1, 0), 1)]
  ⟨2, d, #[0, 0, 0, 1/4, 1/4, 1/2, 1/2, 3/4, 3/4, 1, 1, 1], ks,
    round.map fun ((x, y), w) => l.map fun ((r, z), k) => (c + vec (r * x) (r * y) z, w * k)⟩
/-- The ball of radius 5 about a place as one spline, its poles those of two quarters of a circle up the axis. -/
def splineBall (c : P3) : Spline :=
  let h := root 2 / 2
  turnedSpline c 2 #[0, 0, 0, 1/2, 1/2, 1, 1, 1] #[((0, -5), 1), ((5, -5), h), ((5, 0), 1), ((5, 5), h), ((0, 5), 1)]
/-- The spheroid of these half axes about the z axis. -/
def spheroidal (a c : Float) : Shape := Net.ellipsoid {} a a c
/-- The elliptic cylinder of these half axes, 10 high. -/
def ovalDrum (a b : Float) : Shape := standing (oval a b) 0 10
/-- The cylinder of radius 3 from z = -10 up to where a plane through the origin, leaning that far, cuts it. -/
def slantCut (angle : Float) : Shape :=
  Net.rod (pt 0 0 (-10)) (pt 0 0 8) 3 ∩ Net.halfSpace (pt 0 0 0) (pt (-(degF angle).sin) 0 (degF angle).cos) 40

/-- What a mill of radius `R`, its end's corner rounded to `c`, passes through from `z0` to `z1` as its upright axis runs
along level curves, one after another: the walls to each side of each, and the mill where it starts and stops. -/
def milledAlong (l : Array Path) (R c z0 z1 : Float) : Shape :=
  let up := pt 0 0 1
  let walls := l.flatMap fun f => #[1.0, -1.0].flatMap fun s =>
    let at_ := fun (u w z : Float) => let p := f u + (Path.out f up u).smul (s * w); pt p.x p.y z
    #[(⟨fun u v => at_ u R (z0 + c + (z1 - z0 - c) * v), .spline⟩ : Skin),
      ⟨fun u v => let t := Net.pi / 2 * v; at_ u (R - c + c * t.sin) (z0 + c - c * t.cos), .spline⟩]
  let all := l.flatMap fun f => (Array.range 33).map fun i => f (i.real / 32)
  let lo := all.foldl Net.lower all[0]!; let hi := all.foldl Net.upper all[0]!; let m := (lo + hi).smul 0.5
  let floor := Net.flat (pt (m.x + 0.0123) (m.y + 0.0217) z0) (pt (hi.x - m.x + 2 * R) 0 0) (pt 0 (hi.y - m.y + 2 * R) 0)
  let mill := fun (o : Pt) => (Net.turned { o := pt o.x o.y z0 } #[.arc (R - c, c) c (-Net.pi / 2) 0, .line (R, c) (R, z1 - z0)]).skins
  ⟨walls.push floor ++ mill (l[0]! 0) ++ mill (l.back! 1), fun p =>
    let q := pt p.x p.y 0
    let far := l.foldl (fun m f => min m (leastOf fun t => let d := f t - q; (d.x * d.x + d.y * d.y).sqrt)) 1e300
    let h := p.z - z0
    if h > z1 - z0 then h - (z1 - z0) else if h ≥ c then far - R else if far ≤ R - c then -h
    else ((far - R + c) * (far - R + c) + (h - c) * (h - c)).sqrt - c, false⟩

def patchPart (net : Array (Array Pt)) (u0 v0 : Float) : Skin :=
  let s := Net.bezier net
  ⟨fun u v => s.at_ (u0 + (1 - u0) * u) (v0 + (1 - v0) * v), .spline⟩


/-- A square root the kernel finds exactly. -/
def sqrt (x : Surd) : Surd := (x.root?).getD 0
scoped prefix:max "√" => sqrt
/-- Of an angle in degrees, as the kernel takes it. -/
def cosd (a : Rat) : Surd := (degrees a).1
def sind (a : Rat) : Surd := (degrees a).2
def tand (a : Rat) : Surd := sind a / cosd a
def cotd (a : Rat) : Surd := cosd a / sind a
/-- The ring sector the swung tools cut: 8 to 12 from the z axis, 1 either side of z = 0, from 0° to 60°. -/
def ringBlock : Solid := (revolve [(8, -1), (12, -1), (12, 1), (8, 1)]).sector (cosd 60) (sind 60)
/-- What is left of it by a turned tool upright 10 from its axis, swung about it from −140° to 30°: its outline up its one side. -/
def swungIn (start : P2) (legs : List Leg) : Res Solid := do
  return ringBlock \ (← carried start legs (vec (10 * cosd (-140)) (10 * sind (-140)) 0) [.round (0, 0) true (10 * cosd 30, 10 * sind 30)])
/-- A turned tool's outline with a flat foot and head: up its side `r` from the foot to `h`. -/
def drum (r h : Surd) : List Leg := [.to (r, 0), .to (r, h), .to (0, h)]

end Bench
