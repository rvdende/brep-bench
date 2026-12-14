/-
#3DBenchy put together, as `kernels/cadrs/src/cases/integration/benchy.rs` does it. Its hull, rail, well and lesser
parts are in `benchy/`; here are the wheelhouse under its roof, the rail's inner rims and the whole.
-/
import benchy.Parts
open LeanKernel Net
open scoped FloatConst
namespace Bench.Benchy

/-! ### The wheelhouse and its roof -/

/-- The roof's plane: its way up and how far along that it is. -/
def roofUp : Pt := (pt (-0.09584575252026) 0 0.995396198367).unit
def roofHigh : Float := 38.797324468046355
def onRoof (p : Pt) : Pt := p + roofUp.smul (roofHigh - roofUp.dot p)

/-- A straight eave: an arc of 0.75 from the wall out and one of 0.4 from there up, by their middles and ends, slid along
`axis` from one place to another. -/
structure Eave where
  axis : Pt
  c0 : Pt
  c1 : Pt
  p0 : Pt
  p1 : Pt
  p2 : Pt
  lo : Float
  hi : Float
deriving Inhabited

def eaves (_ : Unit) : Array Eave :=
  let long := fun (m : Pt → Pt) => (⟨(m (pt (-0.993736852162) (-0.05771709207863) (-0.09568597565356))).unit,
    m (pt (-3.028409684358) 8.664899580118 34.917818974928), m (pt (-3.1301416402483437) 8.53052219589798 36.05540120393896),
    m (pt (-2.986821425785423) 7.916310925782757 34.93745168615927), m (pt (-3.0947566121066235) 8.577262155626654 35.6597204286304),
    m (pt (-3.1531221898566777) 8.92985538756265 36.053188428688394), -15.756595768258833, 4.249331411682822⟩ : Eave)
  #[⟨pt 0 (-1) 0, pt (-8.428416358939) 0 34.397857471972, pt (-8.333550022989) 0 35.543937913435,
      pt (-7.678673365208) 0 34.417490183203, pt (-8.366547009406) 0 35.145301238144, pt (-8.731708502336) 0 35.505599612427,
      -7.169184668183, 7.169184668183⟩,
    long id, long across,
    ⟨pt 0 1 0, pt 13.960188096986 0 36.553634885505, pt 13.761384992045 0 37.686320775531,
      pt 13.212500096686 0 36.6124792073, pt 13.830533898112 0 37.292343074652, pt 14.159543471392 0 37.724659076539,
      -8.332597034961, 8.332597034961⟩]

/-- One of its arcs slid along it, from the lower of its sides to the upper. -/
def Eave.arc (e : Eave) (c a b : Pt) (r : Float) : Skin :=
  let x := (a - c).unit; let y := (e.axis.cross x).unit
  let turn := Float.atan2 ((b - c).dot y) ((b - c).dot x)
  ⟨fun u v => c + e.axis.smul (e.lo + (e.hi - e.lo) * u) + x.smul (r * (turn * v).cos) + y.smul (r * (turn * v).sin), .cyl c e.axis r⟩

/-- A corner's net with its two end rows on the eaves' own arcs of 0.75, which it comes to within 0.001. -/
def onEaves (net : Array (Array Pole)) : Array (Array Pole) := Id.run do
  let ends : Array (Pt × Pt × Pt) := (eaves ()).flatMap fun e => #[e.lo, e.hi].map fun t => (e.p0 + e.axis.smul t, e.c0 + e.axis.smul t, e.axis)
  let mut net := net
  for i in [0, net.size - 1] do
    let row := net[i]!; let first := row[0]!; let last := row[2]!
    let (w, c, d) : Pt × Pt × Pt := ends.foldl (fun m x => if (x.1 - last.p).len < (m.1 - last.p).len then x else m) ends[0]!
    let r := first.p - c
    let a := (r - d.smul (r.dot d)).unit; let b := (w - c).unit; let h := (a + b).unit; let k := h.dot a
    let p0 : Pole := ⟨c + a.smul 0.75, first.w⟩
    let p1 : Pole := ⟨c + h.smul (0.75 / k), (first.w * last.w).sqrt * k⟩
    let p2 : Pole := ⟨w, last.w⟩
    net := net.set! i #[p0, p1, p2]
  return net

/-- A sheet ended short, on a curve across it that it comes to within 0.005. (It goes on from where it begins as it did, so
that it lies smooth beside the sheet before it still.) -/
def endedOn (s : Skin) (to : Path) : Skin :=
  let foot := tabled (fun v => let (a, b) := s.footOut (to v) 0.9 v; pt a b 0) 1e-12
  let off := tabled (fun v => let q := foot.at_ v; to v - s.at_ q.x q.y) 1e-12
  ⟨fun u v => let q := foot.at_ v; let w := u * u * (3 - 2 * u); s.at_ (q.x * u) (v + (q.y - v) * w) + (off.at_ v).smul w, .spline⟩

/-- Of a corner's row of sheets what is between a curve on them and the wall, which is where their second number is 1: a
sheet to each of them the curve goes over. -/
def cornerUnder (net : Array Skin) (f : Path) : Array Skin := Id.run do
  -- (On which of some of them a place is, and how far along that.)
  let foot := fun (first stop : Nat) (p : Pt) => Id.run do
    let mut far := 1e300
    let mut best : Nat × Float := (0, 0)
    for i in [first:stop] do
      let s := net[i]!
      let (u, v) := s.footOut p 0.5 0.5
      let d := (s.at_ (max 0 (min 1 u)) v - p).len
      if d < far then far := d; best := (i, u)
    return best
  let along := fun (first stop : Nat) (t : Float) => let (i, u) := foot first stop (f t); i.real + u
  let a := along 0 net.size 0; let b := along 0 net.size 1
  let mut cuts : Array Float := #[0]
  for j in [1:net.size] do
    let i := if a < b then j else net.size - j; let m := i.real
    if (m - a) * (m - b) < 0 && (m - a).abs > 1e-6 && (m - b).abs > 1e-6 then
      let mut lo := 0.0; let mut hi := 1.0
      for _ in [0:50] do
        let t := (lo + hi) / 2
        -- (The two that meet there tell.)
        if (along (i - 1) (i + 1) t < m : Bool) == (a < b : Bool) then lo := t else hi := t
      cuts := cuts.push ((lo + hi) / 2)
  cuts := cuts.push 1
  let mut out := #[]
  for k in [1:cuts.size] do
    let a := cuts[k - 1]!; let b := cuts[k]!
    let g : Path := fun t => f (a + (b - a) * t)
    let s := net[(foot 0 net.size (g 0.5)).1]!
    let edge := tabled (fun t => let (u, v) := s.footOut (g t) 0.5 0.5; pt u v 0) 1e-12
    -- (What the curve is off the sheet is made up for along it.)
    let off := tabled (fun t => let q := edge.at_ t; g t - s.at_ q.x q.y) 1e-12
    out := out.push (⟨fun t w => let q := edge.at_ t; s.at_ q.x (q.y + (1 - q.y) * w) + (off.at_ t).smul (1 - w), .spline⟩ : Skin)
  return out

/-- Where a place of a wall's top comes down to on the deck: along the upright edge of the corner it is at. -/
def toDeck (p : Pt) : Pt :=
  let side := pt 0.05545101143225 (if p.y > 0 then -0.998118205779 else 0.998118205779) 0.02617694830789
  let d := side.cross (if p.x < 3 then pt 0.999657324976 0 0.02617694830785 else pt (-0.996917333733) 0 0.07845909572786)
  p + d.smul ((8.5 - p.z) / d.z)

/-- The wheelhouse: from the deck up its walls, out round its eaves, up to the roof's plane, the rim there rounded 0.4. -/
def wheelhouse (_ : Unit) : Shape :=
  let eaves := eaves ()
  let low := eaves.map fun e => e.arc e.c0 e.p0 e.p1 0.75
  let high := eaves.map fun e => e.arc e.c1 e.p1 e.p2 0.4
  -- The four corners' nets, and the three lips over each, their lower side first.
  let sheets := fun (t : Tree) (fit : Array (Array Pole) → Array (Array Pole)) =>
    let l := t.items; (nurbsNet l[0]!.nat l[1]!.nat l[2]!.values l[3]!.values (fit l[4]!.net)).map (·[0]!)
  let nets := (tree roofCorners).items
  let corners := (nets.extract 0 4).map (sheets · onEaves)
  let lips := (nets.extract 4 16).map fun t => (sheets t id).map fun s =>
    if roofUp.dot (s.at_ 0.5 0) < roofUp.dot (s.at_ 0.5 1) then s else (⟨fun u v => s.at_ u (1 - v), .spline⟩ : Skin)
  -- (At the front a short lip runs on under the long one beside it: it ends where that does.)
  let lips := #[(8, 7), (9, 10)].foldl (init := lips) fun lips (short, long) =>
    let to : Path := fun v => lips[long]!.back!.at_ 1 v
    lips.modify short fun l => l.set! (l.size - 1) (endedOn l.back! to)
  let rounds := (corners.mapIdx fun i c => ((lips.extract (3 * i) (3 * i + 3)).flatten.map fun s => Task.spawn fun _ => cornerUnder c (s.at_ · 0)).flatMap Task.get).flatten
  let lips := lips.flatten
  let flatWall := fun (f g : Path) => ruled f g (.plane (f 0) ((f 1 - f 0).cross (g 0 - f 0)).unit)
  let raised := fun (f : Path) => (fun t => onRoof (f t) : Path)
  let rim := fun (v : Float) (s : Skin) => (fun u => s.at_ u v : Path)
  let up := high.map (fun s => flatWall (rim 1 s) (raised (rim 1 s))) ++ lips.map fun s => ruled (rim 1 s) (raised (rim 1 s))
  let down := low.map (fun s => let f := rim 0 s; flatWall f (line (toDeck (f 0)) (toDeck (f 1)))) ++
    rounds.map fun s => ruled (rim 1 s) fun t => toDeck (rim 1 s t)
  let walls := low ++ high ++ rounds ++ lips ++ up ++ down
  -- (What is in it is told by its own sheets with lids; its two flat ends are each one sheet.)
  let x := pt roofUp.z 0 (-roofUp.x)
  let lids := #[(roofUp.smul roofHigh + x.smul 2.7, up), (pt 2.7 0 8.5, down)].flatMap fun (c, l) =>
    Net.lid c (l.map fun s => let f := rim 1 s; if ((f 0 - c).cross (f 1 - c)).z > 0 then f else reversed f)
  -- (The plane's place nearest the origin is at x = -3.7: the roof goes from 5.3 behind that to 17.7 before it.)
  let roof := flat (roofUp.smul roofHigh + x.smul 6.2 + pt 0 0.3 0) (x.smul 14 + pt 0 1.1 0) (pt 0 13 0 - x.smul 0.9)
  let body : Shape := ⟨walls ++ #[roof, flat (pt 2.7 0.3 8.5) (pt 14 1.1 0) (pt (-0.9) 13 0)], (closed (walls ++ lids)).side, false⟩
  body.rounded (spinesAll (sided body up true) (sided body #[roof] true) 0.4) 1.2

/-! ### The whole -/

/-- The hull with its rail and pads, less its well, the rail's inner rims rounded 0.2: a ball in the rail, under its top and
outside what is cut from it. -/
def shell (_ : Unit) : Shape :=
  let hull := Task.spawn fun _ => hullRailed ()
  let tool := wellTool ()
  let l := spinesAll (sided tool tool.skins false) (sided railPlate (railPlate.skins.extract 0 5) true) 0.2
  (hull.get.less #[tool]).rounded (rolling l tool.side fun p => -(railPlate.side p)) 0.6

/-- With the rod holder at the stern, the corner round its foot filled 0.2. -/
def withRodHolder (s : Shape) : Shape :=
  let post := rodHolder
  let round := post.skins.filter fun k => match k.form with | .cyl .. => true | _ => false
  let middle := rodTop - rodUp.smul 2.5; let reach := pt 3 3 3
  let near := (s.skins.map fun (k : Skin) => Task.spawn fun _ =>
    let g := k.grid 1e300; if meets g.lo g.hi (middle - reach) (middle + reach) then some k else none).filterMap Task.get
  let l := spinesAll (sided s near false) (sided post round false) 0.2
  (s ∪ post).filled (rolling l s.side post.side) 0.6

/-- The hull and what stands on it, with its rooms and openings cut and its fittings in: all but the engravings. -/
def fitted (_ : Unit) : Shape :=
  let openings := #[door 1, door (-1), backWindow, frontWindow]
  let house := Task.spawn fun _ => wheelhouse ()
  let hull := withRodHolder (shell ())
  let built := Shape.unite (#[hull, house.get, chimney, coaming] ++ openings.map (·.1))
  .unite #[built.less (#[cabinRoom, flue, cargoHold] ++ openings.map (·.2)), console, wheel]

def boat (_ : Unit) : Shape := (fitted ()).less (bores ++ keelCutters () ++ wallCutters ()) ∪ plaque ()

end Bench.Benchy
