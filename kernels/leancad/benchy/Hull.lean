import benchy.Tools
import benchy.Nets
import benchy.Bridges
import benchy.Letters
/-!
The hull (`kernels/cadrs/src/shared/benchy/hull.rs`) and the parts drawn straight from the tables.
-/
open LeanKernel Net
open scoped FloatConst
namespace Bench.Benchy

/-- The hull's starboard side: a row of sheets to each span along it, each row from the keel up. -/
def sideNet : Array (Array Skin) := nurbsNet 3 3 (tree hullU).values (tree hullV).values (tree hull).net

/-- The transom, ruled between the sides' stern ends. -/
def transom : Array Skin := (sideNet[0]!).map fun s => ⟨fun u v => let p := s.at_ 0 v; (across p).mix p u, .spline⟩

/-- The two sides, the transom, the keel and the top. -/
def hullSharp : Shape :=
  let side := sideNet.flatten
  let walls := side ++ side.map mirror ++ transom
  let cover := fun (z : Float) => flat (pt 0.7 0.3 z) (pt 33 2.1 0) (pt (-1.3) 20 0)
  -- (What is between the two heights within the walls: those told by their own sheets, with lids.)
  let lids := #[(0.0, 0), (30, 2)].flatMap fun (z, k) => sideNet.flatMap fun row =>
    let s := row[k]!; let v := if z == 0 then 0.0 else 1.0
    #[(⟨fun u w => let p := s.at_ u v; pt p.x ((2 * w - 1) * p.y) z, .plane (pt 0 0 z) (pt 0 0 1)⟩ : Skin)]
  let body := closed (walls ++ lids)
  ⟨walls ++ #[cover 0, cover 30], body.side, false⟩

/-- The outermost rows of the sides and the transom, run on a little up and down. -/
def upright (row : Array Skin) : Array Skin :=
  row.mapIdx fun i s => part s 0 1 (if i = 0 then -0.15 else 0) (if i + 1 = row.size then 1.15 else 1)

/-- The hull with its stem and its two transom corners rounded 2. -/
def hullOuter : Shape :=
  let s := hullSharp
  let inward := fun (k : Skin) (o : Pt) => let n := k.normal 0.5 0.5; if n.dot (o - k.at_ 0.5 0.5) > 0 then 1.0 else -1.0
  let pairs := fun (a b : Array Skin) (o : Pt) => (a.flatMap fun x => b.map fun y =>
    Task.spawn fun _ => spines x y (inward x o) (inward y o) 2).flatMap Task.get
  let bow := upright sideNet.back!; let stern := upright sideNet[0]!; let back := upright transom
  let l := pairs bow (bow.map mirror) (pt 10 0 15) ++ pairs stern back (pt (-10) 0 15) ++ pairs (stern.map mirror) back (pt (-10) 0 15)
  s.rounded l 6

/-! ### The letters -/

def letters (table : String) (dir : Pt) (depth : Float) : Array Shape :=
  (tree table).items.map fun letter =>
    slid (letter.items.flatMap fun loop => loop.items.flatMap fun c => c.curve.spans) dir depth
def keelCutters (_ : Unit) : Array Shape := letters keelLetters (pt 0 0 (-1)) 0.5
def sternCutters (_ : Unit) : Array Shape := letters sternLetters (pt 0.923685292969278 0 0.38315203190411556) 4
def wallCutters (_ : Unit) : Array Shape := letters wallLetters (pt 0.999657324976 0 0.02617694830785) 0.1

/-! ### The well's limits and the rail -/

/-- What bounds the well aft: the transom's inner profile over the deck, slid across the boat. -/
def sternLimit : Shape :=
  let ks := #[0.292540530324, 0.292540530324, 0.292540530324, 0.292540530324, 0.33885526461, 0.33885526461,
    0.342134843652, 0.342134843652, 0.342134843652, 0.342134843652]
  let poles := #[(-26.70258992952, 9.206513678876), (-26.83408351714, 9.63482338652), (-26.95363770071, 10.0611412883),
    (-27.06733654718, 10.515530330814), (-27.07479441425, 10.545592715886), (-27.08219182292, 10.575669545068)].map
      fun (x, z) => (⟨pt x (-20) z, 1⟩ : Pole)
  let wall := longer (Nurbs.spans ⟨3, ks, poles⟩) (0.342134843652 - 0.33885526461) 0.05
  let low := start wall[0]!; let top := stop wall.back!
  let c := pt (-25.746626656513858) (-20) 9.500000000012
  let deck := pt c.x (-20) 8.5; let right := pt 40 (-20) 8.5; let over := pt 40 (-20) 60; let clear := pt top.x (-20) 60
  slid (#[line right deck, arc c (pt 1 0 0) (pt 0 0 1) 1 (-Net.pi / 2) (Float.atan2 (low.z - c.z) (low.x - c.x) - (if low.z > c.z && low.x < c.x then 2 * Net.pi else 0))] ++ wall ++
    #[line top clear, line clear over, line over right]) (pt 0 1 0) 40

def yAxis : Pt := pt 0 1 0
def zAxis : Pt := pt 0 0 1
def ramp : Pt := pt (-0.8167244002192078) 0 0.5770279491381468
def foredeck : Pt := pt (-0.28720688576101716) 0 0.9578685738510573
def sheerX : Float := -23.0812226811
def sheerZ : Float := 113.72480466156
def sheerR : Float := 103.08213815102
/-- A place in the section plane y = -20. -/
def sp (x z : Float) : Pt := pt x (-20) z
/-- The arc about `c` in that plane from `a` to `b`, the way their angles run. -/
def circle (c : Pt) (r : Float) (a b : Pt) : Path :=
  arc c (pt 1 0 0) (pt 0 0 1) r (Float.atan2 (a.z - c.z) (a.x - c.x)) (Float.atan2 (b.z - c.z) (b.x - c.x))

/-- The rail's plan: round its stern corner, along its long side and round its bow, starboard's. -/
def railPlan : Array Path :=
  let big := pt (-57.94942370201) (-330.6868313859) 8; let mid := pt 6.268561066884 25.512539121029 8
  let stern := pt (-27.05649931161) (-9.120436814916) 8
  let (rb, rm, rs) := (320.92692986437, 41.01497309429, 2.12)
  let toward := fun (a b : Pt) (r : Float) => a + (b - a).unit.smul r
  let join := toward big mid rb; let rear := toward big stern rb
  let front := pt 34 (mid.y - (rm * rm - (34 - mid.x) * (34 - mid.x)).sqrt) 8
  let first := pt (-29.17649931161) stern.y 8
  -- (The short way round from `a` to `b`.)
  let plan := fun (c : Pt) (r : Float) (a b : Pt) =>
    let x := Float.atan2 (a.y - c.y) (a.x - c.x); let y := Float.atan2 (b.y - c.y) (b.x - c.x)
    let x := if y - x > Net.pi then x + 2 * Net.pi else x; let y := if x - y > Net.pi then y + 2 * Net.pi else y
    arc c (pt 1 0 0) (pt 0 1 0) r x y
  #[plan stern rs first rear, plan big rb rear join, plan mid rm join front]

/-- The section of the rail's top or underside: the sheer's arc, a round into the ramp, the ramp, a
round into the foredeck, the foredeck. The sheer's radius there, how far out the ramp is and the
round's radius, then the second round's middle and radius and how far out the foredeck is. -/
def contour (r d round : Float) (c : Pt) (r2 d2 : Float) (x0 x1 : Float) : Array Path :=
  let n := ramp; let o := sp sheerX sheerZ
  let gap := n.dot (pt o.x 0 o.z) - (d + round)
  let foot := o - n.smul gap
  let fillet := foot + (pt (-n.z) 0 n.x).smul ((r - round) * (r - round) - gap * gap).sqrt
  let join := o + (fillet - o).unit.smul r
  let left := sp x0 (sheerZ - (r * r - (x0 - sheerX) * (x0 - sheerX)).sqrt)
  #[circle o r left join, circle fillet round join (fillet - n.smul round), line (fillet - n.smul round) (c + n.smul r2),
    circle c r2 (c + n.smul r2) (c + foredeck.smul r2),
    line (c + foredeck.smul r2) (sp x1 ((d2 - foredeck.x * x1) / foredeck.z))]
def railTop (x0 x1 : Float) : Array Path :=
  contour sheerR 4.4026905107586485 2 (sp 10.797214604128387 19.446266249520868) 2 17.52593293781024 x0 x1
def railUnder (x0 x1 : Float) : Array Path :=
  contour (sheerR + 1.7) 2.7026905107585595 3 (sp 11.538404141692 18.415722719741) 1.5 15.8259329378074 x0 x1

def aftSpace : Shape := Net.box (pt (-32) (-18) 5) (pt 6 18 33)

/-- The bow's support: the body between the rail's two profiles run on above the one and below the other. -/
def bowSupport : Shape :=
  let sec := fun (knots up down : String) (more : Float) (t : Float) =>
    let ks := (tree knots).values
    let poles := (tree up).poles.zipWith (fun a b => (⟨a.p + (b.p - a.p).smul t, 1⟩ : Pole)) (tree down).poles
    let l := Nurbs.spans ⟨3, ks, poles⟩
    if more == 0 then l else longer l (Id.run do
      let mut last := 0.0
      for i in [1:ks.size] do if ks[i]! > ks[i - 1]! then last := ks[i]! - ks[i - 1]!
      return last) more
  let at_ := fun (t : Float) =>
    let side := sec sideKnots sideUpper sideLower 0.01 t; let port := sec portKnots portUpper portLower 0.01 t
    side ++ #[line (stop side.back!) (stop port.back!)] ++ port ++ sec noseKnots noseUpper noseLower 0 t
  let a := at_ (-4); let b := at_ 5
  let walls := a.zipWith (fun f g => ruled f g) b
  let m := (a[0]! 0.5 + b[0]! 0.5).smul 0.5
  -- (Its ends are flat, or nearly.)
  let end_ := fun (l : Array Path) => Net.lid (l.foldl (fun s f => s + (f 0.5).smul (1 / l.size.real)) ⟨0, 0, 0⟩) l
  closed (walls ++ end_ a ++ end_ b)

/-- What is inside a great cylinder by the bow, and all aft of x = 6. -/
def carrier (c : Pt) (from_ : Float := -0.08) : Skin :=
  let w := pt 0 (if c.y > 0 then -1 else 1) 0; let x := if c.y > 0 then foredeck.cross w else w.cross foredeck
  let x := if x.x < 0 then -x else x
  ⟨fun u v => let a := from_ + (0.52 - from_) * u; c + w.smul (79.2 * a.cos) + x.smul (79.2 * a.sin) + foredeck.smul (40 * v - 20), .cyl c foredeck 79.2⟩
def starCarrier : Pt := pt 0.5250219254374002 63.32482544083301 18.245162074951487
def portCarrier : Pt := pt (-1.604318518721385) (-63.00761345551) 17.662476605839352
def behind (c : Pt) : Shape := aftSpace ∪ (⟨#[carrier c], fun p => let d := p - c; (d - foredeck.smul (d.dot foredeck)).len - 79.2, false⟩ : Shape)

/-- The rail's outside, its plate and its sides by the bow: the curves of its outline, and of its top and underside. -/
def railX0 : Float := -29.17649931161
def railX1 : Float := 34.0
def railOutside : Shape :=
  let side := railPlan
  let first := start side[0]!; let front := stop side.back!
  slid (side ++ (side.map mirrored).reverse ++ #[line front (across front), line (across first) first]) zAxis 24
def railPlate : Shape :=
  let top := railTop railX0 railX1; let under := railUnder railX0 railX1
  slid (top ++ under ++ #[line (stop top.back!) (stop under.back!), line (start under[0]!) (start top[0]!)]) yAxis 40

/-- The bow's support by its walls alone: its ends are over the rail and under it, its back aft of x = 6. -/
def bowWalls : Shape :=
  let s := bowSupport
  { s with skins := s.skins.filter fun k => let n := (k.normal 0.5 0.5).unit; n.z.abs < 0.5 }
/-- The rail as a band, sharp; and with its rims rounded, the lower ones after its port side is cut. -/
def railRaw : Shape := railOutside ∩ railPlate ∩ behind starCarrier ∩ (aftSpace ∪ bowWalls) ∩ behind portCarrier
def rail (_ : Unit) : Shape :=
  let support := bowWalls
  let sharp := railOutside ∩ railPlate ∩ behind starCarrier ∩ (aftSpace ∪ support)
  let star := carrier starCarrier 0.06; let port := carrier portCarrier 0.08
  let sides := railOutside.skins.extract 0 6 ++ railOutside.skins.extract 7 8
  -- (A sheet's side the body is on, by the body's sheets looking out.)
  let way := fun (s : Shape) (k : Skin) => if k.looksOut s.side 1e-5 then -1.0 else 1.0
  let walls := (support.skins.map fun k => (k, way support k))
  let walls := walls.push (star, way (behind starCarrier) star)
  let rims := fun (faces : Array Skin) (walls : Array (Skin × Float)) =>
    (spinesAll walls (faces.map fun f => (f, way railPlate f)) 0.2).filterMap fun s =>
      -- (What holds it in by the bow does so from x = 6 on.)
      if (s.path 0).x > 6 && (s.path 1).x > 6 then some s else none
  let all := fun (faces : Array Skin) =>
    spinesAll (sides.map fun k => (k, way railOutside k)) (faces.map fun f => (f, way railPlate f)) 0.2
  let upper := sharp.rounded (all (railPlate.skins.extract 0 5) ++ rims (railPlate.skins.extract 0 5) walls) 0.6
  let cut := upper ∩ behind portCarrier
  cut.rounded (all (railPlate.skins.extract 5 10) ++ rims (railPlate.skins.extract 5 10) (walls.push (port, way (behind portCarrier) port))) 0.6

/-! ### The bridges over the hawse pipes -/

/-- What is over a bridge, 3 square to the foredeck, and a strip 1 wide inboard of its foot; its
surface run on by `more` past the edge it has on the pipe's bore. -/
def bridge (t : Tree) (more : Float := 0) : Shape :=
  let l := t.items
  let rows := l[1]!.items.map Tree.poles
  let net := (Array.range (rows[0]!).size).map fun i => rows.map (·[i]!)
  let s := nurbsNet 3 2 l[0]!.values #[0, 0, 0, 1, 1, 1] net
  let up := (pt (-0.2872068857610172) 0 0.9578685738510571).smul 3
  let inward := pt 0 (if ((net[0]!)[0]!).p.y < 0 then 1 else -1) 0
  let top := s.map fun row => if more == 0 then row[0]! else part row[0]! 0 1 0 (1 + more)
  let raise := fun (f : Path) => ruled f (fun t => f t + up)
  let foot := top.map fun k => (fun t => k.at_ t 0 : Path)
  let high := fun (k : Skin) => (⟨fun u v => k.at_ u v + up, .spline⟩ : Skin)
  let floor := foot.map fun f => ruled f fun t => f t + inward
  closed (top ++ top.map high ++ floor ++ floor.map high ++ foot.map (fun f => raise fun t => f t + inward) ++ top.map (fun k => raise fun t => k.at_ t 1) ++
    #[raise (top[0]!.at_ 0 ·), raise (top.back!.at_ 1 ·), raise (floor[0]!.at_ 0 ·), raise (floor.back!.at_ 1 ·)])
def bridgeTools (_ : Unit) : Array Shape := (tree bridges).items.map bridge
/-- With the pipes' bores. -/
def hawseTools (_ : Unit) : Array Shape := ((tree bridges).items.map (bridge · 0.05)).mapIdx fun i b =>
  let s := if i = 0 then -1.0 else 1.0
  let axis := pt 0.7071067811866493 (0.6984011233336535 * s) (-0.11061587104094556)
  let c := pt 24.198656672801327 (4.574626653109219 * s) 20.86803163687767
  b ∪ Net.rod (c - axis.smul 3) (c + axis.smul 3) 2

/-- The parts by the names `BENCHY_STAGE` has for them in cadrs's recipe. -/
def stages : List (String × (Unit → Shape)) := [
  ("hull_sharp", fun _ => hullSharp),
  ("hull", fun _ => hullOuter),
  ("stern_limit", fun _ => sternLimit),
  ("bow_support", fun _ => bowSupport),
  ("rail", rail),
  ("rail_raw", fun _ => railRaw),
  ("bridge0", fun _ => (bridgeTools ())[0]!),
  ("bridge1", fun _ => (bridgeTools ())[1]!),
  ("bridge_bore", fun _ => (hawseTools ())[1]!),
  ("keel_glyph", fun _ => (keelCutters ())[0]!),
  ("stern_glyph", fun _ => (sternCutters ())[0]!),
  ("wall_glyph", fun _ => (wallCutters ())[0]!)]

end Bench.Benchy
