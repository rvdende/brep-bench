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
/-- Walls through a section at each height, all its corners joined straight, between flat ends. -/
def column (zs : Array Float) (n : Nat) (corner : Nat → Float → Pt) : Shape :=
  let cuts := zs.zip (zs.extract 1 zs.size)
  let side := fun (i : Nat) (t : Float) => Net.line (corner i t) (corner ((i + 1) % n) t)
  let cap := fun (t : Float) => Net.lid ((Array.range n).foldl (fun s i => s + (corner i t).smul (1 / n.real)) (pt 0 0 0)) ((Array.range n).map fun i => side i t)
  let closed := fun (t : Float) => (corner 0 t - corner 1 t).len < 1e-9
  ⟨(cuts.flatMap fun (a, b) => (Array.range n).map fun i => ⟨fun u v => side i (a + (b - a) * v) u, .spline⟩) ++
    (if closed zs[0]! then #[] else cap zs[0]!) ++ (if closed zs.back! then #[] else cap zs.back!), fun _ => 1, true⟩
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
/-- A square at the foot drawn into a circle: a flat triangle to each side, part of a cone to each corner. -/
def transition (k : Float) : Shape :=
  let quarter := fun (i : Nat) (t : Float) => let a := Net.pi / 2 * (i.real + t); pt (15 * k * a.cos) (15 * k * a.sin) (30 * k)
  let corner := fun (i : Nat) => #[pt (20 * k) (20 * k) 0, pt (-20 * k) (20 * k) 0, pt (-20 * k) (-20 * k) 0, pt (20 * k) (-20 * k) 0][i % 4]!
  let four := Array.range 4
  let cone := fun (i : Nat) => Net.ruled (fun _ => corner i) (quarter i)
  let flat := fun (i : Nat) =>
    let a := corner i; let b := corner (i + 1); let c := quarter i 1
    Net.ruled (fun _ => c) (Net.line a b) (.plane a ((b - a).cross (c - a)).unit)
  ⟨four.map cone ++ four.map flat ++ Net.lid (pt 0 0 0) (Net.sides (four.map corner)) ++ Net.lid (pt 0 0 (30 * k)) (four.map quarter), fun _ => 1, true⟩
/-- Level rectangles with a corner on this curve and the others on its images. -/
def onGuides (l : Array Pt) : Shape :=
  column #[0, 1] 4 fun i t =>
    let p := Net.bez l t
    let (a, b) := #[(1.0, 1.0), (-1, 1), (-1, -1), (1, -1)][i]!
    pt (a * p.x) (b * p.y) p.z
/-- The block under the bicubic dome. -/
def domeBlock : Shape :=
  let l : Array (Array Float) := #[#[4, 6, 7, 5], #[6, 14, 12, 7], #[5, 13, 16, 8], #[3, 6, 8, 6]]
  let top := fun (x y : Float) => (Net.bez (l.map fun r => pt (Net.bez (r.map fun z => pt z 0 0) (y / 20)).x 0 0) (x / 20)).x
  ⟨Net.under bezierDome 0, fun p => max (max (max (-p.x) (p.x - 20)) (max (-p.y) (p.y - 20))) (max (-p.z) (p.z - top p.x p.y)), false⟩
/-- The barrel vault that runs along `x`, its top of radius 15. -/
def vault (x y : Pt) : Shape :=
  let a := (12.0 / 15).asin
  let f : Frame := { x, y }
  let top : Skin := ⟨fun u v => let t := (2 * v - 1) * a; f.at_ (24 * u - 12) (15 * t.sin) (1 + 15 * t.cos), .cyl (pt 0 0 1) x 15⟩
  ⟨Net.under #[#[top]] 0, fun p => let q := f.back p
    max (max (q.x.abs - 12) (q.y.abs - 12)) (max (-q.z) ((q.y * q.y + (q.z - 1) * (q.z - 1)).sqrt - 15)), false⟩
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
/-- The block that is part of a ring about the z axis, `h` either way. -/
def ringPart (h from_ wide : Float) : Shape :=
  let at_ := fun (r u z : Float) => let a := degF (from_ + wide * u); pt (r * a.cos) (r * a.sin) z
  let wall := fun (r : Float) => (⟨fun u v => at_ r u (h * (2 * v - 1)), .cyl (pt 0 0 0) (pt 0 0 1) r⟩ : Skin)
  let level := fun (z : Float) => (⟨fun u v => at_ (8 + 4 * v) u z, .plane (pt 0 0 z) (pt 0 0 1)⟩ : Skin)
  let end_ := fun (u : Float) => let a := degF (from_ + wide * u)
    (⟨fun s v => at_ (8 + 4 * s) u (h * (2 * v - 1)), .plane (pt 0 0 0) (pt (-a.sin) a.cos 0)⟩ : Skin)
  let m := degF (from_ + wide / 2)
  ⟨#[wall 8, wall 12, level h, level (-h), end_ 0, end_ 1], fun p =>
    let r := (p.x * p.x + p.y * p.y).sqrt
    let t := Float.atan2 (p.y * m.cos - p.x * m.sin) (p.x * m.cos + p.y * m.sin)
    max (max (8 - r) (r - 12)) (max (p.z.abs - h) (r * (t.abs - degF (wide / 2)))), false⟩
/-- What a cutter draws on a screw about the z axis that far either way. -/
def milled (rise a : Float) (tool : Shape) : Shape :=
  ({ rise, start := -(degF a), stop := degF a } : Net.Screw).sweep tool true
/-- Curves each with places along it, how far apart those are, and the box they are all in. -/
structure Row where
  l : Array (Path × Array Pt × Float)
  lo : Pt
  hi : Pt
def placed (l : Array Path) : Row :=
  let l := l.map fun f =>
    let q := (Array.range 17).map fun i => f (i.real / 16)
    (f, q, (Array.range 16).foldl (fun m i => max m (q[i + 1]! - q[i]!).len) 0)
  let all := l.flatMap (·.2.1)
  let g := l.foldl (fun m x => max m x.2.2) 0; let pad := pt g g g
  ⟨l, all.foldl Net.lower all[0]! - pad, all.foldl Net.upper all[0]! + pad⟩
/-- The least distance to a row of curves, below zero within them: they go round in the plane of x
and y. From well outside their box, that to the box. -/
def inRow (r : Row) (p : Pt) : Float := Id.run do
  let dx := max (max (r.lo.x - p.x) (p.x - r.hi.x)) 0; let dy := max (max (r.lo.y - p.y) (p.y - r.hi.y)) 0
  let away := (dx * dx + dy * dy).sqrt
  if away > 0.2 * (r.hi - r.lo).len then return away
  let n := 16
  let mut far := 1e300; let mut odd := false
  for (f, q, step) in r.l do
    for i in [0:n + 1] do
      let d := (q[i]! - p).len
      if d - step < far && d ≤ (q[i - 1]! - p).len && d ≤ (q[min n (i + 1)]! - p).len then
        far := min far (f (Net.nearest f p (i.real / n.real)) - p).len
    for i in [0:n] do
      let a := q[i]!; let b := q[i + 1]!
      if (a.y > p.y) != (b.y > p.y) then
        -- (Where it crosses, on the curve itself, if it may be either side.)
        let x := if p.x < min a.x b.x - step then a.x else if p.x > max a.x b.x + step then a.x else
          (f (Net.zeroNear (fun t => (f t).y - p.y) ((i.real + (p.y - a.y) / (b.y - a.y)) / n.real) (i.real / n.real) ((i + 1).real / n.real))).x
        if p.x < x then odd := !odd
  return if odd then -far else far
def splineBar (k : Float) : Shape :=
  let l := Net.closedSpans 3 (#[(3.5, 0), (4.5, -1.5), (8, -1.5), (12, -1), (12, 1), (8, 1.5), (4.5, 1.5)].map fun (x, z) => pt (x * k) (z * k) 0)
  let row := placed l
  let f : Frame := ⟨pt 0 (-8 * k) 0, pt 1 0 0, pt 0 0 1, pt 0 1 0⟩
  let wall := l.map fun g => (⟨fun u v => let p := g u; f.at_ p.x p.y (16 * k * v), .spline⟩ : Skin)
  let end_ := fun (h : Float) => Net.lid (f.at_ (8 * k) 0 h) (l.map fun g u => let p := g u; f.at_ p.x p.y h)
  let bar : Shape := ⟨wall ++ end_ 0 ++ end_ (16 * k), fun p =>
    let q := f.back p
    max (inRow row (pt q.x q.y 0)) (max (-q.z) (q.z - 16 * k)), false⟩
  Net.rod (pt 0 0 0) (pt 0 0 (20 * k)) (5 * k) \ ({ rise := 6 * k, start := degF (-90), stop := degF 1350 } : Net.Screw).sweep bar true

/-- The points within `r` of a prism on a convex outline from one height to another, its curves
each with the way out of it. -/
def roundedPrism (l : Array (Path × Path)) (c : Pt) (z0 z1 r : Float) : Shape :=
  let up := pt 0 0 1; let at_ := fun (f : Path) (z : Float) (t : Float) => f t + up.smul z
  let ends := #[(z0, pt 0 0 (-1)), (z1, up)]
  let walls := l.flatMap fun (f, n) =>
    let g := fun t => f t + (n t).smul r
    #[Net.ruled (at_ g z0) (at_ g z1)] ++ ends.map fun (z, w) => rolled (at_ f z) n (fun _ => w) r
  let corners := (Array.range l.size).flatMap fun i =>
    let (f, n) := l[i]!; let (_, m) := l[(i + 1) % l.size]!
    let a := n 1; let b := m 0
    if (a - b).len < 1e-9 then #[] else
      let p := f 1
      let arc := Net.turnTo a b
      let g := fun u => p + (arc u).smul r
      #[Net.ruled (at_ g z0) (at_ g z1)] ++ ends.map fun (z, w) =>
        rolled (fun _ => p + up.smul z) arc (fun _ => w) r
  ⟨walls ++ corners ++ ends.flatMap fun (z, w) => Net.lid (c + up.smul z + w.smul r) (l.map fun (f, _) t => f t + up.smul z + w.smul r), fun _ => 1, true⟩
/-- The spheroid of these half axes about the z axis with its surface moved out that far. -/
def spheroidSkins (a c d : Float) : Array Skin :=
  (Array.range 4).flatMap fun h => (Array.range 2).map fun k => ⟨fun u v =>
    let s := Net.pi / 2 * (h.real + u); let t := Net.pi / 2 * (k.real - 1 + v)
    let l := ((c * t.cos) * (c * t.cos) + (a * t.sin) * (a * t.sin)).sqrt
    let x := a * t.cos + d * c * t.cos / l
    pt (x * s.cos) (x * s.sin) (c * t.sin + d * a * t.sin / l), .spline⟩
/-- How far a point is outside the spheroid, below zero within. -/
def spheroidFar (a c : Float) (p : Pt) : Float :=
  let x := (p.x * p.x + p.y * p.y).sqrt
  let d := leastOf fun t => let t := Net.pi * (t - 0.5); let q := pt (a * t.cos - x) 0 (c * t.sin - p.z); q.len
  if x * x / (a * a) + p.z * p.z / (c * c) < 1 then -d else d
def spheroidShell (a c d : Float) : Shape :=
  ⟨spheroidSkins a c 0 ++ spheroidSkins a c (-d), fun p => let f := spheroidFar a c p; max f (-d - f), false⟩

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
/-- The cylinder of radius 3 cut aslant at that angle, and all within `d` of it. -/
def slantGrown (angle d : Float) : Shape :=
  let k := (degF angle).tan
  let up := (pt (-k) 0 1).unit; let down := pt 0 0 (-1)
  let foot := (oval 3 3).map (atZ (-10)); let top := (oval 3 3).map fun f t => let p := f t; pt p.x p.y (k * p.x)
  let way := (oval 1 1)
  let to := fun (f g : Path) (t : Float) => f t + (g t).smul d
  ⟨(Array.range 4).flatMap (fun i => #[
      Net.ruled (to foot[i]! way[i]!) (to top[i]! way[i]!) (.cyl (pt 0 0 0) (pt 0 0 1) (3 + d)),
      rolled foot[i]! way[i]! (fun _ => down) d,
      rolled top[i]! way[i]! (fun _ => up) d]) ++
    Net.lid (pt 0 0 (-10 - d)) (foot.map (to · fun _ => down)) ++ Net.lid (up.smul d) (top.map (to · fun _ => up)), fun _ => 1, true⟩
/-- A curve of the half plane `(r, z)` turned about the z axis, in halves. -/
def spun (f : Path) (form : Net.Form := .spline) : Array Skin :=
  #[0.0, 1.0].map fun h => ⟨fun u v => let p := f v; let a := Net.pi * (h + u); pt (p.x * a.cos) (p.x * a.sin) p.z, form⟩
/-- A cylinder about the z axis with its upper rim rounded by a quarter of an ellipse. -/
def pin (r h a b : Float) : Shape :=
  let z := pt 0 0 1
  ⟨spun (Net.line (pt 0 0 0) (pt r 0 0)) (.plane (pt 0 0 0) z) ++ spun (Net.line (pt r 0 0) (pt r 0 (h - b))) (.cyl (pt 0 0 0) z r) ++
    spun (fun t => let t := Net.pi / 2 * t; pt (r - a + a * t.cos) 0 (h - b + b * t.sin)) ++ spun (Net.line (pt (r - a) 0 h) (pt 0 0 h)) (.plane (pt 0 0 h) z), fun _ => 1, true⟩
def bean : Array Path := Net.closedSpans 3 (#[(-10.0, -5.0), (0, -7), (10, -5), (12, 4), (4, 7), (0, 3), (-4, 7), (-12, 4)].map fun (x, y) => pt x y 0)

/-- The section at each height from one to another, its curves in step, with flat ends seen whole from `c`. -/
def sectioned (z0 z1 : Float) (sec : Float → Array Path) (c : Pt) : Shape :=
  let end_ := fun (z : Float) => Net.lid (pt c.x c.y z) (((sec z).filter fun f => (f 1 - f 0).len > 1e-9).map (atZ z))
  ⟨(Array.range (sec z0).size).map (fun i => ⟨fun u v => let z := z0 + (z1 - z0) * v; (sec z)[i]! u + pt 0 0 z, .spline⟩) ++ end_ z0 ++ end_ z1, fun _ => 1, true⟩
/-- A frame whose sections are drawn in `(x, z)`, and go along `y` up to `l`. -/
def sideways (l : Float) : Frame := ⟨pt 0 l 0, pt 1 0 0, pt 0 0 1, pt 0 (-1) 0⟩
def arcOf (c : Pt) (r a b : Float) : Path := fun t => let x := degF (a + (b - a) * t); c + pt (r * x.cos) (r * x.sin) 0
/-- A cylinder on a row of curves from the plane of x and y up, told by how far out of them a place is. -/
def drum (l : Array Path) (far : Pt → Float) (z0 z1 : Float) : Shape :=
  let s := stacked #[l.map (atZ z0), l.map (atZ z1)]
  ⟨s.skins, fun p => max (far (pt p.x p.y 0)) (max (z0 - p.z) (p.z - z1)), false⟩
/-- A flat sheet that looks up, as a body that is all below it. -/
def floorAt (z reach : Float) : Shape := ⟨#[Net.flat (pt 0.0123 0.0217 z) (pt reach 0 0) (pt 0 reach 0)], fun p => p.z - z, false⟩
def wallsOf (s : Shape) (n : Nat) : Shape := ⟨s.skins.extract 0 n, s.side, false⟩
/-- How far a place is from a convex body by its faces, below zero within. -/
def farFrom (faces : Array (Array Pt)) : Pt → Float :=
  let all := faces.flatten
  let m := (all.foldl (· + ·) (pt 0 0 0)).smul (1 / all.size.real)
  let planes := faces.map fun l => let n := ((l[1]! - l[0]!).cross (l[2]! - l[0]!)).unit; (l, if n.dot (l[0]! - m) > 0 then n else -n)
  fun p => Id.run do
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
  let at_ := fun (x y z : Float) => pt (x * (a - lean * z - k)) (y * (b - lean * z - k)) z
  let ring := #[(-1.0, -1.0), (1, -1), (1, 1), (-1, 1)]
  let low := ring.map fun (x, y) => at_ x y r; let high := ring.map fun (x, y) => at_ x y (h - r)
  let up := pt 0 0 1; let four := Array.range 4
  let way := four.map fun i => ((low[(i + 1) % 4]! - low[i]!).cross (high[i]! - low[i]!)).unit
  let quad := fun (l : Array Pt) (n : Pt) => let l := l.map (· + n.smul r); Net.ruled (Net.line l[0]! l[1]!) (Net.line l[3]! l[2]!) (.plane l[0]! n)
  let edge := fun (p q n m : Pt) => rolled (Net.line p q) (fun _ => n) (fun _ => m) r
  let faces := #[low, high] ++ four.map fun i => #[low[i]!, low[(i + 1) % 4]!, high[(i + 1) % 4]!, high[i]!]
  let far := farFrom faces
  ⟨#[quad low (-up), quad high up] ++ four.flatMap (fun i =>
      let j := (i + 1) % 4; let n := way[i]!; let m := way[j]!
      let arc := Net.turnTo n m
      #[quad #[low[i]!, low[j]!, high[j]!, high[i]!] n, edge low[i]! low[j]! n (-up), edge high[i]! high[j]! n up, edge low[j]! high[j]! n m,
        rolled (fun _ => low[j]!) arc (fun _ => -up) r, rolled (fun _ => high[j]!) arc (fun _ => up) r]),
    fun p => far p - r, false⟩

/-- A patch by its poles, over a part of its numbers. -/
def patchPart (net : Array (Array Pt)) (u0 v0 : Float) : Skin :=
  ⟨fun u v => Net.bezierNet net (u0 + (1 - u0) * u) (v0 + (1 - v0) * v), .spline⟩
/-- The block from the floor up to a patch, over a rectangle of x and y: `at_` has the patch's numbers over a place. -/
def blockUnder (net : Array (Array Pt)) (u0 v0 x0 y0 : Float) (at_ : Float → Float → Float × Float) : Shape :=
  ⟨Net.under #[#[patchPart net u0 v0]] 0, fun p =>
    let (x, y) := (min 1 (max x0 p.x), min 1 (max y0 p.y))
    let (u, v) := at_ x y
    max (max (max (x0 - p.x) (p.x - 1)) (max (y0 - p.y) (p.y - 1))) (max (-p.z) (p.z - (Net.bezierNet net u v).z)), false⟩
/-- Poles in rows straight along y from 0 to 1, a tenth higher there. -/
def ridge (xs zs : Array Float) : Array (Array Pt) := xs.zipWith (fun x z => #[pt x 0 z, pt x 1 (z + 0.1)]) zs
/-- The numbers of such a patch over a place, where its x is the square of 2u - 1. -/
def overSquare (x y : Float) : Float × Float := ((1 + x.sqrt) / 2, y)

/-- A right-handed thread's ridge about the z axis between two radii: its middle at height `z0` over the x axis, `half r`
to each side of it along the axis at a radius; drawn over some half turns from the `from_`th. -/
def threadRidge (pitch ra rb z0 : Float) (half : Float → Float) (from_ : Int) (turns : Nat) : Shape :=
  let part := fun (i : Nat) (f : Float → Float × Float) => (⟨fun u v =>
    let a := Net.pi * (Float.ofInt from_ + i.real + u); let (r, z) := f v
    pt (r * a.cos) (r * a.sin) (z0 + pitch * a / (2 * Net.pi) + z), .spline⟩ : Skin)
  let at_ := fun (v : Float) => ra + (rb - ra) * v
  let turns := (Array.range turns).flatMap fun i => #[
    part i fun v => (rb, half rb * (2 * v - 1)), part i fun v => (at_ v, half (at_ v)),
    part i fun v => (at_ v, -(half (at_ v))), part i fun v => (ra, half ra * (2 * v - 1))]
  ⟨turns, fun p =>
    let r := (p.x * p.x + p.y * p.y).sqrt
    let t := (p.z - z0) / pitch - Float.atan2 p.y p.x / (2 * Net.pi); let t := (t - t.round).abs * pitch
    max (max (ra - r) (r - rb)) ((t - half r) * 0.8), false⟩
/-- Turned about the z axis from an outline in `(r, z)`. -/
def lathed (l : Array (Float × Float)) : Shape := Net.turned {} (Net.outline l)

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
/-- All within `r` of a level curve that bends on no less. -/
def tubed (f : Path) (r : Float) (parts : Nat) : Shape :=
  let way := fun (t : Float) => (f.rate t).unit
  let wall := (Array.range parts).flatMap fun k => (Array.range 4).map fun i => (⟨fun u v =>
    let t := (k.real + u) / parts.real; let a := Net.pi * ((i.real + v) / 2 + 0.21); let w := way t
    f t + (pt (-w.y) w.x 0).smul (r * a.cos) + pt 0 0 (r * a.sin), .spline⟩ : Skin)
  let wall := (wall.map fun s => Net.netted s.at_ (r * 1e-9)).flatten
  let end_ := fun (t : Float) => let w := way t
    (Net.turned ⟨f t, pt (-w.y) w.x 0, pt 0 0 1, w⟩ ((Array.range 2).map fun k => .arc (0, 0) r (Net.pi * (k.real / 2 - 0.5)) (Net.pi * (k.real / 2))) ).skins
  ⟨wall ++ end_ 0 ++ end_ 1, fun p => leastOf (fun t => (f t - p).len) - r, false⟩
/-- The rack's pitch line rolled on a circle of radius 20 about the y axis, 60° either way. -/
def rolling : Net.Motion :=
  let y := pt 0 1 0
  -- As placed the line touches at (20, 0, 0); turned by `a`, it has been slid back by as much of it as the circle.
  let a := fun (t : Float) => Net.pi / 3 * (2 * t - 1)
  ⟨fun t p => Net.Motion.turn (pt 0 0 0) y (a t) (p + pt 0 0 (20 * a t)), fun t p => Net.Motion.turn (pt 0 0 0) y (-a t) p - pt 0 0 (20 * a t)⟩
def plusTool : Shape :=
  let arm := fun (x y : Float) => Net.box (pt (-x) (-y) (-10)) (pt x y 0)
  let s := arm 30 4 ∪ arm 4 30
  let l := #[(30.0, -4.0), (30, 4), (4, 4), (4, 30), (-4, 30), (-4, 4), (-30, 4), (-30, -4), (-4, -4), (-4, -30), (4, -30), (4, -4)]
  let at_ := fun (z : Float) (i : Nat) => let (x, y) := l[i % 12]!; pt x y z
  ⟨(Array.range 12).map (fun i => let n := ((at_ 0 (i + 1)) - at_ 0 i).cross (pt 0 0 1)
      Net.ruled (Net.line (at_ (-10) i) (at_ (-10) (i + 1))) (Net.line (at_ 0 i) (at_ 0 (i + 1))) (.plane (at_ 0 i) n.unit)) ++
    #[-10.0, 0].flatMap fun z => Net.lid (pt 0 0 z) ((Array.range 12).map fun i => Net.line (at_ z i) (at_ z (i + 1))), s.side, false⟩

end Bench
