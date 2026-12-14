import benchy.Hull
/-!
The parts of planes and round surfaces (`kernels/cadrs/src/shared/benchy/model.rs`).
-/
open LeanKernel Net
open scoped FloatConst
namespace Bench.Benchy


/-- The wheelhouse's room, between the inner planes of its walls. -/
def cabinRoom : Shape := cell #[(zAxis, 8.5), (zAxis, 36.6136507064),
  (pt (-0.999657324976) 0 (-0.02617694830785), 4.775097214215193), (pt (-0.996917333733) 0 0.07845909572786, -8.299188357376673),
  (pt 0.05545101143225 (-0.998118205779) 0.02617694830789, -5.152480459862143),
  (pt 0.05545101143225 0.998118205779 0.02617694830789, -5.152480459862143)] (pt 3 0 20)

/-- The chimney about the upright line x = -4: a cone of two degrees, two rounds of 0.3 out to 3.5,
a lip of 0.3 into its top. -/
def chimney : Shape :=
  let (r0, z0) := (3.31949250452, 44.71201909779); let (r1, z1) := (3.2, 45.3)
  let (jr, jz) := (3.25974625226, 45.006009548895)
  let foot := 2.75 + (rad 2).tan
  let a0 := Net.pi - rad 2
  turned { o := pt (-4) 0 0 } #[.line (0, 38) (foot, 38), .line (foot, 38) (r0 + 0.3 * a0.cos, z0 + 0.3 * a0.sin),
    .arc (r0, z0) 0.3 a0 (Float.atan2 (jz - z0) (jr - r0)), .arc (r1, z1) 0.3 (Float.atan2 (jz - z1) (jr - r1)) 0,
    .line (3.5, 45.3) (3.5, 47.7), .arc (3.2, 47.7) 0.3 0 (Net.pi / 2), .line (3.2, 48) (0, 48)]
    (Frame.along (pt (-4) 0 0) zAxis)
def flue : Shape := Net.rod (pt (-4) 0 37) (pt (-4) 0 49) 1.5

/-- The edge between two planes of a convex body, each by its way out and how far along it, cut to a
ball's round from one place to another. -/
def planeRound (n m : Pt × Float) (r : Float) (a b : Pt) : Spine :=
  -- The line as far inside both, at the places nearest those.
  let (x, p) := n; let (y, q) := m
  let w := (x.cross y).unit; let c := x.dot y; let k := 1 / (1 - c * c)
  let s := ((p - r) - c * (q - r)) * k; let t := ((q - r) - c * (p - r)) * k
  let o := x.smul s + y.smul t
  ⟨line (o + w.smul (a.dot w)) (o + w.smul (b.dot w)), fun _ => x, fun _ => y, r⟩

/-- The cargo box's coaming, its back corners rounded upright and its sides drafted 5°. -/
def coaming : Shape :=
  let (r, back, front, half) := (1.285, -17.99837560406, -6.0, 5.998375604067)
  let z := 8.5
  let p := fun (x y : Float) => pt x y z
  let upright := slid #[line (p front (-half)) (p front half), line (p front half) (p (back + r) half),
    arc (p (back + r) (half - r)) (pt 0 1 0) (pt (-1) 0 0) r 0 (Net.pi / 2), line (p back (half - r)) (p back (-half + r)),
    arc (p (back + r) (-half + r)) (pt (-1) 0 0) (pt 0 (-1) 0) r 0 (Net.pi / 2), line (p (back + r) (-half)) (p front (-half))] zAxis (15.5 - z)
  let (sn, cs) := ((rad 5).sin, (rad 5).cos)
  let side := 4.775149677103197; let rear := 16.729486054195185
  let drafted := cell #[(zAxis, z), (zAxis, 15.5), (pt 1 0 0, front), (pt (-cs) 0 (-sn), rear), (pt 0 cs (-sn), side), (pt 0 (-cs) (-sn), side)] (pt (-12) 0 10)
  let round := fun (s : Float) => planeRound (pt (-cs) 0 (-sn), rear) (pt 0 (s * cs) (-sn), side) r (pt (-18) (6 * s) 7) (pt (-18) (6 * s) 17)
  upright ∩ drafted.rounded #[round 1, round (-1)] 2
def cargoHold : Shape := Net.box (pt (-15.99783683962) (-3.997836839629) 6.5) (pt (-8.994837046651) 3.997836839629 16)

/-! ### The openings -/

/-- An arch of that radius about `c` over its legs, which go down past the deck, on the plane square to `inward`, slid along it. -/
def tiltedArch (c inward : Pt) (r depth : Float) : Shape :=
  let n := inward.unit; let up := (zAxis - n.smul n.z).unit; let along := (up.cross n).unit
  let at_ := fun (x z : Float) => c + along.smul x + up.smul z
  slid #[line (at_ (-r) (-20)) (at_ r (-20)), line (at_ r (-20)) (at_ r 0), arc c along up r 0 (Net.pi / 2), arc c along up r (Net.pi / 2) Net.pi,
    line (at_ (-r) 0) (at_ (-r) (-20))] n depth

/-- A door's frame: the arch over legs that lean with the door's jambs. -/
def leaningArch (c inward : Pt) (side r depth : Float) : Shape :=
  let n := inward.unit; let up := (zAxis - n.smul n.z).unit; let along := (up.cross n).unit
  let aft := (pt 0.998118416142 (0.05610004451364 * side) 0.02474696677265).unit
  let fore := (pt (-0.995376852441) (-0.05320150821483 * side) 0.07996574984009).unit
  let a := c - aft.smul r; let b := c - fore.smul r
  let down := fun (m : Pt) => let d := (n.cross m).unit; if d.z > 0 then -d else d
  let la := a + (down aft).smul 20; let lb := b + (down fore).smul 20
  let angle := fun (p : Pt) => let q := p - c; Float.atan2 (q.dot up) (q.dot along)
  let x := angle a; let y := angle b; let tau := 2 * Net.pi
  let turn := (x - y) - tau * ((x - y) / tau).floor
  let (s, e) := if (y + turn * 0.5).sin > 0 then (y, y + turn) else (x + tau - turn, x)
  let m := (s + e) / 2
  -- (The places where the plane cuts the legs: those two are not quite on it.)
  let flat := fun (p : Pt) => p - n.smul ((p - c).dot n)
  slid #[line (flat la) (flat lb), line (flat lb) (c + along.smul (r * y.cos) + up.smul (r * y.sin)), arc c along up r s m, arc c along up r m e,
    line (c + along.smul (r * x.cos) + up.smul (r * x.sin)) (flat la)] n depth

/-- The rectangle within `half + 0.5` either way across, from 0.5 under `low` to 0.5 over `high`, its corners rounded 0.5. -/
def roundedWindow (o across up : Pt) (half low high : Float) : Array Path :=
  let at_ := fun (y t : Float) => o + across.smul y + up.smul t; let q := Net.pi / 2
  #[line (at_ (-half) (low - 0.5)) (at_ half (low - 0.5)), arc (at_ half low) across up 0.5 (-q) 0,
    line (at_ (half + 0.5) low) (at_ (half + 0.5) high), arc (at_ half high) across up 0.5 0 q,
    line (at_ half (high + 0.5)) (at_ (-half) (high + 0.5)), arc (at_ (-half) high) across up 0.5 q (2 * q),
    line (at_ (-half - 0.5) high) (at_ (-half - 0.5) low), arc (at_ (-half) low) across up 0.5 (2 * q) (3 * q)]

/-- A door: what its frame adds, and what it cuts. -/
def door (s : Float) : Shape × Shape :=
  let n := pt (-0.05545101143225) (0.998118205779 * s) (-0.02617694830789); let out := n.unit
  let c := pt 2.042772170971 (8.29949186583 * s) 27.433285144133
  let x := pt 1 0 0
  let skin := cell #[(n, 7.452480459860072), (pt 0 s 0, 6), (x, -10), (x, 14), (zAxis, 8.5), (zAxis, 40)] (pt 2 (7 * s) 20)
  let (d0, d1) := if s > 0 then (4.0, 10.0) else (-10.0, -4.0)
  let jambs := cell #[(pt 0.998118416142 (0.05610004451364 * s) 0.02474696677265, -1.3165790171329144),
    (pt (-0.995376852441) (-0.05320150821483 * s) 0.07996574984009, -4.781150401344379), (yAxis, d0), (yAxis, d1), (zAxis, 8.5), (zAxis, 40)]
    (pt 2 (0.5 * (d0 + d1)) 20)
  (leaningArch c (-out) s 6 5 ∩ skin, tiltedArch (c + out.smul 0.5) (-out) 4.5 6 ∩ jambs)

/-- The back window's bezel and its hole. -/
def backWindow : Shape × Shape :=
  let a := (pt 0.999657324976 0 0.02617694830785).unit; let c := pt (-7.790651624672) 0 27.233302382696
  (Net.rod c (c + a.smul 0.6) 6, Net.rod (c - a.smul 0.5) (c + a.smul 3) 4.5)
/-- The front window's frame and its hole. -/
def frontWindow : Shape × Shape :=
  let n := pt 0.996917333733126 0 (-0.07845909572787); let up := pt 0.07845909572787 0 0.996917333733126
  let low := pt 12.490533486586259 0 23.61410063150852; let top := pt 13.395159604432356 0 35.10846529454841
  (slid (roundedWindow low yAxis up 6.25 0 ((top - low).dot up)) (-n) 0.35,
   slid (roundedWindow (pt 8.5 0 0) yAxis zAxis 4.75 (24.610933473784 + 0.5) (34.111648144249 - 0.5)) (pt 1 0 0) 8)

/-! ### The fittings -/

def consoleWay : Pt := pt (-0.9969173337331253) 0 0.07845909572787993
def console : Shape := cell #[(zAxis, 8.5), (zAxis, 20.5), (consoleWay, -5.80689502304432), (consoleWay, -8.299188357376673),
  (pt 0.05545101143225 0.998118205779 0.02617694830789, -5.152480459862143),
  (pt 0.05545101143225 (-0.998118205779) 0.02617694830789, -5.152480459862143)] (pt 8.5 0 14)
/-- The wheel: 1.5 thick, sunk 0.5 between its rim and its hub. -/
def wheel : Shape :=
  let a := -consoleWay; let m := pt 6.621934062350597 0 19.688932343923852
  let front := m + consoleWay.smul (-5.056895023043873 - consoleWay.dot m)
  let f := Frame.along front a
  turned f #[.line (0, 0) (1.25, 0), .line (1.25, 0) (1.25, 0.5), .line (1.25, 0.5) (3.5, 0.5), .line (3.5, 0.5) (3.5, 0), .line (3.5, 0) (5, 0),
    .line (5, 0) (5, 1.5), .line (5, 1.5) (0, 1.5)]

def rodUp : Pt := pt (-0.2804565499669897) 0 0.9598667217799633
def rodTop : Pt := pt (-27.13424104042) 0.000000000891735 12.474835774703
/-- The rod holder's boss, its rim rounded 0.1. -/
def rodHolder : Shape :=
  turned (Frame.along rodTop (-rodUp)) #[.line (0, 0) (1.65, 0), .arc (1.65, 0.1) 0.1 (-Net.pi / 2) 0, .line (1.75, 0.1) (1.75, 5), .line (1.75, 5) (0, 5)]
/-- The rod holder's and the stern tube's bores. -/
def bores : Array Shape :=
  let o := pt (-24.89058864068) 0.000000000891746 4.795902000464
  #[Net.rod o (o + rodUp.smul 10) 1, Net.rod (pt (-20) 0 1.6) (pt (-29) 0 1.6) 1]

/-! ### The stern's plaque -/

/-- The transom's face inside a rounded rectangle, 0.1 proud, its edges square to the transom. -/
def plaquePanel : Shape :=
  let poles := #[(-25.0, 0.0), (-26.57777641107, 3.312625466187), (-29.69677916398, 9.861137584807), (-30.07483415706, 19.999488379495),
    (-30.02492292061, 26.66940917105), (-30.0, 30.0)].map fun (x, z) => (⟨pt x 0 z, 1⟩ : Pole)
  let l := Nurbs.spans ⟨3, #[0, 0, 0, 0, 0.33885526461, 0.669860758304, 1, 1, 1, 1], poles⟩
  let f := l[0]!
  let dir := pt 0.923685292969278 0 0.38315203190411556; let up := pt (-dir.z) 0 dir.x
  let low := 15.280047115062693
  let outline := roundedWindow (pt 0 0 0) yAxis up 6.5 (low + 0.5) (low + 2.5)
  -- (The place of the transom's section so far up, and the way out from it.)
  let at_ := fun (h : Float) => Id.run do
    let mut t := 0.5
    for _ in [0:30] do
      let e := ((f t).dot up - h) / (((f (t + 1e-6)) - f (t - 1e-6)).dot up * 5e5)
      t := t - e
      if e.abs < 1e-14 then break
    return t
  let out := fun (t : Float) => let d := f (t + 1e-5) - f (t - 1e-5); (pt (-d.z) 0 d.x).unit
  let face := fun (d : Float) => (⟨fun u v => let t := 0.15 + 0.75 * u; f t + (out t).smul d + pt 0 (16 * v - 8) 0, .spline⟩ : Skin)
  let edges := outline.map fun e => (⟨fun u v => let p := e u; let t := at_ (p.dot up); f t + pt 0 p.y 0 + (out t).smul (0.2 * v - 0.05), .spline⟩ : Skin)
  ⟨#[face 0, face 0.1] ++ edges, fun p =>
    let q := pt p.x 0 p.z
    let t := nearest f q 0.5; let h := (f t).dot up
    let d := (q - f t).dot (out t)
    let y := max 0 (p.y.abs - 6.5); let z := max 0 (max (low + 0.5 - h) (h - low - 2.5))
    max (max (-d) (d - 0.1)) ((y * y + z * z).sqrt - 0.5), false⟩
def plaque (_ : Unit) : Shape := plaquePanel.less (sternCutters ())

/-! ### The well -/

/-- The sheets that a row of them is with the side of each that a body is on, or is not. -/
def sided (s : Shape) (l : Array Skin) (within : Bool) : Array (Skin × Float) :=
  (l.map fun k => Task.spawn fun _ => (k, if k.looksOut s.side 1e-6 == within then -1.0 else 1.0)).map Task.get

/-- One side of the well: between its wall, run on past its four sides, and the plane y = 20 over there. -/
def wellWall (sign : Float) : Array (Array Skin) :=
  let us := (tree wellU).values; let vs := (tree wellV).values
  let net := nurbsNet 3 3 us vs ((tree well).net.map fun row => row.map fun p => ⟨pt p.p.x (sign * p.p.y) p.p.z, p.w⟩)
  let spans := fun (k : Array Float) => ((Array.range (k.size - 1)).filter fun i => k[i + 1]! > k[i]!).map fun i => k[i + 1]! - k[i]!
  let su := spans us; let sv := spans vs
  net.mapIdx fun i row => row.mapIdx fun j s =>
    let a := if i = 0 then -0.025 / su[0]! else 0; let b := if i + 1 = net.size then 1 + 0.1 / su.back! else 1
    let c := if j = 0 then -0.05 / sv[0]! else 0; let d := if j + 1 = row.size then 1 + 0.1 / sv.back! else 1
    if a == 0 && b == 1 && c == 0 && d == 1 then s else part s a b c d
def wellHalf (sign : Float) : Shape :=
  let net := wellWall sign; let walls := net.flatten
  let over := fun (p : Pt) => pt p.x (-20 * sign) p.z
  let back := walls.map fun s => (⟨fun u v => over (s.at_ u v), .plane (pt 0 (-20 * sign) 0) yAxis⟩ : Skin)
  let rim := (net[0]!.map fun s => (s.at_ 0 · : Path)) ++ (net.back!.map fun s => (s.at_ 1 · : Path)) ++
    (net.map fun r => (r[0]!.at_ · 0 : Path)) ++ (net.map fun r => (r.back!.at_ · 1 : Path))
  closed (walls ++ back ++ rim.map fun f => ruled f fun t => over (f t))

/-- The well's floor and what is over it. -/
def foredeckWay : Pt := pt (-0.2872068857610172) 0 0.9578685738510571
def above : Shape :=
  let low := sp 5.482111651436 9.5; let high := sp 10.856747283248 13.641213725189
  let n := ramp; let first := low - n; let last := high + n
  let along := pt n.z 0 (-n.x)
  let foot := first + along.smul ((8.5 - first.z) / along.z)
  let begin_ := high + foredeckWay
  let d := foredeckWay.dot (pt 27.921970854318023 0 19.802027304172213)
  let fore := fun (x : Float) => (d - foredeckWay.x * x) / foredeckWay.z
  slid #[line (sp (-40) 8.5) foot, line foot last, arc high (pt 1 0 0) zAxis 1 (Float.atan2 n.z n.x) (Float.atan2 foredeckWay.z foredeckWay.x),
    line begin_ (sp 40 (fore 40)), line (sp 40 (fore 40)) (sp 40 60), line (sp 40 60) (sp (-40) 60), line (sp (-40) 60) (sp (-40) 8.5)] yAxis 40
def openSharp (_ : Unit) : Shape := wellHalf 1 ∩ wellHalf (-1) ∩ above

/-- Its walls rounded 1 into its floor and the ramp into the deck, a ball where the three meet. Where a pipe's bore leaves
nothing of a wall that the ball would touch, it leans on the bore's rim there: for that the halves of it and the bores. -/
def openRound (sharp : Shape) (halves bores : Array Shape := #[]) : Shape :=
  let walls := #[1.0, -1.0].map fun s => (wellWall s).flatten
  let floors := above.skins.extract 0 4
  let deck := floors[0]!; let rise := floors[1]!
  let up := fun (s : Skin) => if (s.normal 0.5 0.5).z > 0 then 1.0 else -1.0
  let in_ := fun (s : Skin) => let p := s.at_ 0.5 0.5; if (s.normal 0.5 0.5).y * p.y < 0 then 1.0 else -1.0
  let on := floors.map fun b => (b, up b)
  -- (Only the foredeck comes by a bore.)
  let lower := on.extract 0 3; let fore := on.extract 3 4
  let ways := (walls.mapIdx fun i w =>
    let w := w.map fun a => (a, in_ a)
    let rest := spinesAll w lower 1
    let along := spinesAll fore w 1
    match halves[i]? with
    | none => rest ++ along
    | some half =>
      let lean := leaningAll fore w (bores.flatMap fun b => sided b b.skins true) 1
      let open_ : Pt → Float := fun p => bores.foldl (fun m b => min m (b.side p)) (half.side p)
      rest ++ rolling (along ++ lean) (fun p => -(above.side p)) (fun p => -(open_ p))).flatten
  let crease := spines deck rise (up deck) (up rise) 1
  let s := sharp.rounded (ways ++ crease) 4
  -- (Where the crease's ball comes to each wall.)
  let l := crease[0]!
  walls.foldl (init := s) fun s w => Id.run do
    for a in w do
      let y := if (a.at_ 0.5 0.5).y > 0 then 1.0 else -1.0
      if let some (c, p, q, o) := touching a deck rise (in_ a) (up deck) (up rise) 1 (pt (l.path 0.5).x (12 * y) (l.path 0.5).z) then
        let (u, v) := a.footOut (c + p) 0.5 0.5
        if c.y * y > 0 && u ≥ 0 && u < 1 && v ≥ 0 && v < 1 then return s.ballCorner c p q o 1 4
    return s
def capCell : Shape := cell #[(pt (-0.35) 0 1, 21), (pt 1 0 0, -50), (pt 1 0 0, 50), (yAxis, -30), (yAxis, 30), (zAxis, -10)] (pt 0 0 10)
def well_ (_ : Unit) : Shape := openRound (openSharp ()) ∩ sternLimit ∩ capCell

/-! ### The shell -/

/-- The well with its upright corners, two at the stern and one at the stem, rounded 0.6. -/
def wellCorners (_ : Unit) : Shape :=
  -- (What else closes the halves, the stern and what is over the floor lies outside the well, under its floor, over where it
  -- is cut off or past its ends, and would only be cut with the rest.)
  let keep := fun (s : Shape) (l : Array Skin) => (⟨l, s.side, false⟩ : Shape)
  let halves := #[1.0, -1.0].map fun s => keep (wellHalf s) (wellWall s).flatten
  let stop_ := keep sternLimit (sternLimit.skins.extract 1 5)
  let sharp := halves[0]! ∩ halves[1]! ∩ keep above (above.skins.extract 0 4); let round := openRound sharp halves (hawses ())
  let rounds := round.skins.extract sharp.skins.size round.skins.size
  let star := (wellWall 1).flatten; let port := (wellWall (-1)).flatten
  let mean := fun (s : Skin) => (s.at_ 0.5 0.5)
  let near := fun (l : Array Skin) (aft : Bool) => l.filter fun s =>
    #[(0.0, 0.0), (1, 0), (0, 1), (1, 1)].any fun (u, v) => let x : Float := (s.at_ u v).x; if aft then (x < -24 : Bool) else (x > 20 : Bool)
  -- (The walls each by its own half: what is of them may be little.)
  let of_ := fun (y : Float) (aft : Bool) => sided halves[if y > 0 then 0 else 1]! (near (if y > 0 then star else port) aft) true ++
    sided round (near (rounds.filter fun s => (mean s).y * y > 0) aft) true
  let bow := spinesAll (of_ 1 false) (of_ (-1) false) 0.6
  let limit := sided stop_ stop_.skins true
  let stern := #[1.0, -1.0].flatMap fun y => spinesAll (of_ y true) limit 0.6
  -- (Cut off over the sheer and under the walls' own tops, so that the corners' rounds are whole there.)
  let cap := cell #[(pt (-0.32) 0 1, 19.9), (pt 1 0 0, -50), (pt 1 0 0, 50), (yAxis, -30), (yAxis, 30), (zAxis, -10)] (pt 0 0 10)
  (round ∩ stop_).rounded (bow ++ stern) 2 ∩ cap

/-- All that is under the rail's underside, or so far over it. -/
def underRail (more : Float) : Shape :=
  let l := (railUnder (-32) 34).map fun f => (fun t => f t + pt 0 0 more : Path)
  let a := start l[0]!; let b := stop l.back!
  slid (l ++ #[line b (pt b.x (-20) (-3)), line (pt b.x (-20) (-3)) (pt a.x (-20) (-3)), line (pt a.x (-20) (-3)) a]) yAxis 40
/-- The hull's sheets that are not its two flat ones. -/
def hullWalls (h : Shape) : Array Skin := h.skins.filter fun k => (k.normal 0.5 0.5).unit.z.abs < 0.999

/-- A hawse pipe's pad: the hull's side inside its outline, 0.3 proud of it. -/
def pad (i : Nat) : Shape :=
  let y := if i = 0 then -1.0 else 1.0
  let axis := (pt 0.7071067811866493 (0.6984011233336535 * y) (-0.11061587104094556)).unit
  let c := pt 24.198656672801327 (4.574626653109219 * y) 20.86803163687767
  let side := (if i = 0 then sideNet.flatten.map mirror else sideNet.flatten).filter fun s =>
    let g := s.grid 1e300; meets g.lo g.hi (c - pt 5 5 5) (c + pt 5 5 5)
  -- (Its sides' way out, as the pipe goes.)
  let sign := fun (s : Skin) => if (s.normal 0.5 0.5).dot axis > 0 then 1.0 else -1.0
  let signs := side.map sign
  let x := axis.across; let z := axis.cross x
  -- The place of the side along the pipe's way from a place, with the way out there.
  let foot := fun (p : Pt) => Id.run do
    let mut best := p; let mut n := axis; let mut far := 1e300
    for k in [0:side.size] do
      let s := side[k]!
      let mut u := 0.5; let mut v := 0.5
      for _ in [0:25] do
        let (a, b) := s.rates u v
        let d := p - s.at_ u v
        let (a1, a2, b1, b2) := (a.dot x, a.dot z, b.dot x, b.dot z)
        let det := a1 * b2 - a2 * b1
        let du := (d.dot x * b2 - d.dot z * b1) / det; let dv := (a1 * d.dot z - a2 * d.dot x) / det
        let m := min 1 (0.4 / (max du.abs dv.abs + 1e-300))
        u := u + m * du; v := v + m * dv
        if du.abs + dv.abs < 1e-14 || u.abs > 3 || v.abs > 3 then break
      let off := max (max (-u) (u - 1)) (max (-v) (v - 1))
      if off < far then far := off; best := s.at_ u v; n := ((s.normal u v).unit.smul signs[k]!)
    return (best, n)
  let outline := ((tree hawseOutlines).items[i]!).curve.spans
  let walls := outline.map fun f =>
    let at_ := tabled (fun t => (foot (f t)).1) 1e-9; let out := tabled (fun t => (foot (f t)).2) 1e-9
    (⟨fun u v => at_.at_ u + (out.at_ u).smul (0.6 * v - 0.2), .spline⟩ : Skin)
  let inside := outlined (outline.map fun f t => let p := f t; pt (p.dot x) (p.dot z) 0)
  -- (Of each of the side's sheets, as much as the outline takes up with some to spare.)
  let rim := outline.flatMap fun f => (Array.range 17).map fun k => (foot (f (k.real / 16))).1
  let lo := inside.foldl (fun (m : Pt) (o : Outline) => lower m o.lo) ⟨1e300, 1e300, 1e300⟩
  let hi := inside.foldl (fun (m : Pt) (o : Outline) => upper m o.hi) ⟨-1e300, -1e300, -1e300⟩
  let parts : Array (Float × Skin) := side.filterMap fun s => Id.run do
    let mut a := 1e300; let mut b := -1e300; let mut c := 1e300; let mut d := -1e300
    for p in rim do
      let (u, v) := s.footOut p 0.5 0.5
      a := min a u; b := max b u; c := min c v; d := max d v
    let (m, n) := (0.1 * (b - a), 0.1 * (d - c))
    let (e, f, g, h) := (max 0 (a - m), min 1 (b + m), max 0 (c - n), min 1 (d + n))
    if e ≥ f || g ≥ h then return none
    return some (sign s, (⟨fun u v => s.at_ (e + (f - e) * u) (g + (h - g) * v), .spline⟩ : Skin))
  let tops := parts.map fun (k, s) => s.moved (0.3 * k)
  let low := parts.map fun (k, s) => s.moved (-0.15 * k)
  ⟨walls ++ tops ++ low, fun p =>
    -- (No place of it is further than 0.3 from the one of the side below it, which is within the outline.)
    let a := p.dot x; let b := p.dot z
    if (p - c).len > 8 || a < lo.x - 0.3 || a > hi.x + 0.3 || b < lo.y - 0.3 || b > hi.y + 0.3 then 1 else Id.run do
    -- The nearest place of the side.
    let mut best := 1e300; let mut q := p; let mut n := axis
    for k in [0:side.size] do
      let s := side[k]!
      let (u, v) := s.footOut p 0.5 0.5
      if u < -1e-9 || v < -1e-9 || u > 1 + 1e-9 || v > 1 + 1e-9 then continue
      let d := (p - s.at_ u v).len
      if d < best then best := d; q := s.at_ u v; n := (s.normal u v).unit.smul signs[k]!
    if best > 5 then return 1
    let h := (p - q).dot n
    if h > 0.3 || h < -0.15 then return 1
    return if within2 inside (q.dot x) (q.dot z) then -1 else 1, false⟩

/-- The hull cut off a little over the rail's underside. -/
def hullUnder (_ : Unit) : Shape :=
  let hull := hullOuter.get.get
  (⟨(hullWalls hull).push (hull.skins.filter fun k => (k.normal 0.5 0.5).unit.z.abs ≥ 0.999 && (k.at_ 0.5 0.5).z < 1)[0]!, hull.side, false⟩ : Shape) ∩ underRail 0.3
/-- With its rail, the corner between them sharp. -/
def hullWithRail (_ : Unit) : Shape := hullUnder () ∪ rail ()
/-- The same rounded 0.2 into it: by a ball between the hull's walls and the rail, its underside or its own rounds. -/
def hullShoulder (_ : Unit) : Shape :=
  let hull := hullUnder (); let rail := rail (); let outer := hullOuter.get.get
  let l := spinesAll (sided outer (hullWalls outer) false) (sided rail rail.skins false) 0.2
  (hull ∪ rail).filled (rolling l hull.side rail.side) 0.6
/-- The hull under its rail with its pads. -/
def hullRailed (_ : Unit) : Shape := .unite #[hullShoulder (), pad 0, pad 1]

/-- And less its well, with the rail's inner rims still sharp. -/
def wellTool (_ : Unit) : Shape := (hawses ()).foldl (· ∪ ·) (wellCorners ())
def shellSharp (_ : Unit) : Shape := (hullRailed ()).less #[wellTool ()]

def partStages : List (String × (Unit → Shape)) := stages ++ [
  ("cabin_room", fun _ => cabinRoom), ("chimney", fun _ => chimney), ("flue", fun _ => flue), ("coaming", fun _ => coaming),
  ("cargo", fun _ => cargoHold), ("door0", fun _ => (door 1).1), ("door1", fun _ => (door 1).2), ("door2", fun _ => (door (-1)).1), ("door3", fun _ => (door (-1)).2),
  ("back0", fun _ => backWindow.1), ("back1", fun _ => backWindow.2), ("front0", fun _ => frontWindow.1), ("front1", fun _ => frontWindow.2),
  ("console", fun _ => console), ("wheel", fun _ => wheel), ("rod_holder", fun _ => rodHolder), ("panel", fun _ => plaquePanel), ("plaque", plaque),
  ("well_half", fun _ => wellHalf 1), ("above", fun _ => above), ("open_sharp", openSharp), ("open_round", fun _ => openRound (openSharp ())), ("open", well_), ("well_corners", wellCorners), ("pad0", fun _ => pad 0), ("pad1", fun _ => pad 1),
  ("hull_under", hullUnder), ("hull_with_rail", hullWithRail), ("hull_shoulder", hullShoulder),
  ("pads_on_rail", fun _ => hullWithRail () ∪ pad 0 ∪ pad 1),
  ("hull_railed", hullRailed), ("well_tool", wellTool), ("shell_unfilled", fun _ => (hullWithRail () ∪ pad 0 ∪ pad 1) \ wellTool ()), ("shell_sharp", shellSharp)]

end Bench.Benchy
