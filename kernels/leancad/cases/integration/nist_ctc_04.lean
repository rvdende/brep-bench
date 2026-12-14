import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path lathe drawn rounded moulded extruded)
open scoped FloatConst

namespace Bench.integration.nist_ctc_04

-- NIST's machined plate, from the sizes read off its reference.
def solid (_ : Unit) : Res Net.Shape :=
  let both := #[1.0, -1]
  -- A plan the same on both sides of `x = 0`, from its right side going up.
  let sided := fun (l : Array (Float × Float)) (r : Float) => rounded ((l ++ l.reverse.map fun p => (-p.1, p.2)).map fun p => (p, r))
  let loop := fun (l : List (Float × Float)) => drawn (l.getLast!) (l.map .to)
  let point := fun (r : Float) => r / (degF 59).tan
  let hole := fun (p way : Pt) (w deep : Float) =>
    lathe (Frame.along p way) (0, -1) [.to (w, -1), .to (w, deep), .to (0, deep + point w), .to (0, -1)]
  let up := pt 0 0 1
  let plate := extruded {} (sided #[(250, 0), (250, 400), (175, 530), (175, 780)] 25) 0 30
  let bolts := #[(230.0, 60.0), (230, 135), (230, 210), (230, 285), (230, 360), (207, 435), (169, 500), (155, 560), (155, 635),
    (155, 710), (110, 760), (35, 760), (185, 20), (110, 20), (35, 20)].flatMap fun (x, y) => both.map fun s =>
      lathe (Frame.along (pt (s * x) y 0) up) (0, -1) [.to (7, -1), .to (7, 27), .to (11, 31), .to (0, 31), .to (0, -1)]
  let dowels := #[hole (pt 223.588 25 0) up 6.05 15, hole (pt (-148.588) 752.095 0) up 6.05 15]
  -- The pockets in its top, their floors' rims rounded as their corners are.
  let floor := 14.189; let y1 := 491.987169669
  let pockets := both.map fun s =>
    let l := #[(180.0, 87.702), (180, y1 - 65 * 130 / 75), (115, y1), (115, 687.702), (40, 687.702), (40, 87.702)]
    let l := if s > 0 then l else l.reverse.map fun (x, y) => (-x, y)
    moulded {} (rounded (l.map fun p => (p, 5))) (drawn (-5, floor) [.round (-5, floor + 5) true (0, floor + 5), .to (0, 31)])
  -- The body under it: the plate's plan 55 in, its floor's rim rounded and its root filled.
  let l := (75.0 * 75 + 130 * 130).sqrt
  let leaning := fun (x : Float) => 400 - 75 * 55 / l + 130 * (250 - 130 * 55 / l - x) / 75
  let body := moulded {} (sided #[(195, 55), (195, leaning 195), (120, leaning 120), (120, 725)] 13)
    (drawn (-5, -40) [.round (-5, -35) true (0, -35), .to (0, -5), .round (5, -5) false (5, 0), .to (5, 1)])
  let slot := moulded {} (drawn (25, 45) [.to (25, 205), .round (0, 205) true (-25, 205), .to (-25, 45), .to (25, 45)])
    (drawn (0, -45) [.to (0, -17.375), .round (-2.5, -17.375) true (-2.5, -14.875)])
  let wells := both.map fun s =>
    let l := [(84.0, 278.0), (149, 278), (149, 337.1767832), (128.4136805, 398), (104.5863195, 398), (84, 337.1767832)]
    moulded {} (loop (if s > 0 then l else l.reverse.map fun p => (-p.1, p.2)))
      (drawn (11, -41) [.to (5, -35), .to (5, -18.75), .round (0, -18.75) true (0, -13.75)])
  let root := fun (r z0 : Float) (d : Float) => drawn (d, z0) [.to (d, -40 - r), .round (d + r, -40 - r) false (d + r, -40), .to (d + r, -39)]
  -- The two bosses with a groove along them, and the two cut off aslant.
  let rows := #[305.0, 505]
  let bosses := rows.map fun y => moulded {} (loop [(-36, y + 4), (36, y + 4), (36, y + 146), (-36, y + 146)]) (root 4 (-90) 4)
  let groove := extruded ⟨pt 0 665 0, pt 1 0 0, up, pt 0 (-1) 0⟩
    (drawn (-12.5, -95) [.to (12.5, -95), .to (12.5, -65), .round (0, -65) true (-12.5, -65), .to (-12.5, -95)]) 0 370
  let drills := rows.flatMap fun y => #[Net.rod (pt (-45) (y + 97.5) (-78)) (pt 45 (y + 97.5) (-78)) 5] ++
    #[30.0, 75, 120].flatMap fun d => both.map fun s => hole (pt (s * 26.25) (y + d) (-90)) up 3.325 25
  let tilt := degF 22; let square := pt 0 (-tilt.sin) tilt.cos
  let on := fun (x y : Float) => pt x y (-40 - (225 - y) * tilt.tan)
  let wedges := both.map fun s =>
    let c := s * 95
    moulded {} (drawn (c + 30, 105) [.to (c + 30, 240), .to (c - 30, 240), .to (c - 30, 105), .round (c, 105) true (c + 30, 105)]) (root 5 (-110) 0) \
      Net.halfSpace (on c 150) square 150
  let seats := both.flatMap fun s =>
    #[105.0, 193.0824663].map (fun y => hole (on (s * 95) y) square 5.1 30) ++
    #[132.8155164, 165.2669507].map fun y => lathe (Frame.along (on (s * 95) y) square) (0, -5)
      [.to (10, -5), .to (10, 20), .to (6, 20), .to (6, 40), .to (0, 40 + point 6), .to (0, -5)]
  let part := (bolts ++ dowels ++ pockets).foldl (· \ ·) plate ∪ (#[slot] ++ wells).foldl (· \ ·) body
  .ok ((#[groove] ++ drills ++ seats).foldl (· \ ·) ((bosses ++ wedges).foldl (· ∪ ·) part))

end Bench.integration.nist_ctc_04
