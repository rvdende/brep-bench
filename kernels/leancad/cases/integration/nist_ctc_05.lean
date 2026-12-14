import cases.util
open LeanKernel Solid Bench
open Net (Pt Shape Frame lathe drawn extruded)
open scoped FloatConst

namespace Bench.integration.nist_ctc_05

-- NIST's two marks on the block, in `(y, z)`, as the lines and arcs read off its reference.
def glyphs : Array ((Float × Float) × List Net.Step) := #[
  ((1.69265687496519, 10.3778546282353), [.to (1.25, 10.3778546282353), .to (1.25, 10.5), .to (1.72882250607604, 10.5),
    .round (1.72882250607604, 10.3716150881575) false (1.81598732463879, 10.2773549163259),
    .to (1.37896266253378, 9.87322690934665),
    .round (1.3900459011481, 9.86124147768439) true (1.39141162828604, 9.84497422408407),
    .to (1.84055118110236, 9.84497422408408), .to (1.84055118110236, 9.72165670944015),
    .to (1.3884701524474, 9.72165670944015),
    .round (1.3884701524474, 9.86012686188755) false (1.3019458459733, 9.96823573066334),
    .to (1.70704814902472, 10.3409583707626),
    .round (1.69265687496519, 10.3565998629558) true (1.69265687496519, 10.3778546282353)]),
  ((1.71610194229913, 8.51346033194547), [.to (1.25, 8.51346033194547), .to (1.25, 8.63560570371012), .to (1.71610194229913, 8.63560570371012),
    .to (1.71610194229913, 9.25332500108906),
    .round (1.6607600871795, 9.25785189772627) true (1.60523339340753, 9.25785189772627),
    .to (1.60523339340753, 8.87884556052007), .round (1.42761669670376, 8.90713003020326) false (1.25, 8.87884556052007),
    .to (1.25, 9.47728991360805), .round (1.41518652340094, 9.47728991360805) false (1.41518652340094, 9.64247643700899),
    .to (1.84055118110236, 9.64247643700899), .to (1.84055118110236, 9.51915892236507),
    .to (1.41518652340094, 9.51915892236507),
    .round (1.41518652340094, 9.47614471654209) true (1.37217231757797, 9.47614471654209),
    .to (1.37217231757796, 8.8969531470689),
    .round (1.42749160634977, 8.90404780639419) true (1.48305433937623, 8.8992165953875),
    .to (1.48305433937623, 9.25558844940766),
    .round (1.66154633987058, 9.26912872059931) false (1.84055118110236, 9.26912872059931),
    .to (1.84055118110236, 8.26112626314114), .to (1.71610194229913, 8.26112626314114),
    .to (1.71610194229913, 8.51346033194547)])]

-- NIST's turned and milled part, in inches as it was drawn, from the sizes read off its reference.
def solid (_ : Unit) : Res Net.Shape :=
  let r := 0.25
  let alongX : Frame := ⟨pt 0 0 0, pt 0 1 0, pt 0 0 1, pt 1 0 0⟩
  let lathed := fun (l : List (Float × Float)) => lathe {} l.head! (l.tail.map .to)
  -- The flange and the hub, turned in one with the round between them; and each by itself, for what stands on both.
  let turned := lathe {} (0, 0) [.to (11, 0), .to (11, 1), .to (6 + r, 1), .round (6 + r, 1 + r) false (6, 1 + r), .to (6, 4.75),
    .to (5.75, 5), .to (0, 5), .to (0, 0)]
  let flange := lathed [(0, 0), (11, 0), (11, 1), (0, 1)]
  let hub := lathed [(0, 0.5), (6, 0.5), (6, 4.75), (5.75, 5), (0, 5)]
  -- The rib: its sides stand on both, and where they meet the hub its crown and the flat on that are rounded too.
  let high := (64.0 - 3.5 * 3.5).sqrt - 5.75
  let sides := (Net.box (pt (-10.5) (-2.75) 0.5) (pt 10.5 2.75 3)).rooted #[flange, hub] r fun p => p.x.abs < 10.4 && p.z < 3
  let crown := (extruded alongX (drawn (3.5, 0.5) [.to (3.5, high), .round (0, -5.75) true (-3.5, high), .to (-3.5, 0.5), .to (3.5, 0.5)])
    (-10.4) 10.4).rooted #[hub] r fun p => p.z > 1.5
  let flat := (Net.halfSpace (pt 0 0 2.15) (pt 0 0 1) 11).rooted #[hub] r
  let body := (turned ∪ (sides ∩ crown ∩ flat)) ∩ Net.box (pt (-10.375) (-12) (-1)) (pt 10.375 12 6)
  let bore := lathed [(0, -0.5), (5.875, -0.5), (5, 0.375), (5, 4), (0, 4)]
  -- The block: what is behind each of its walls, which lean and stand on the hub's flat top, rounded there.
  let top := Net.halfSpace (pt 0 0 5) (pt 0 0 1) 9
  let wall := fun (foot out : Pt) (lean : Float) =>
    (Net.halfSpace foot (out.smul lean.cos - (pt 0 0 1).smul lean.sin) 8).rooted #[top] r
  let a := degF 12.5; let back := -3.33; let front := back + 2 / a.cos
  let disc := lathe { o := pt 0 (-2) 0 } (0, 4.5) [.to (5 + r, 4.5), .to (5 + r, 5), .round (5 + r, 5 + r) false (5, 5 + r), .to (5, 12), .to (0, 12), .to (0, 4.5)]
  let x := pt 1 0 0; let y := pt 0 1 0
  let strip := disc ∩ wall (pt 2.5 0 5) x 0 ∩ wall (pt (-2.5) 0 5) (-x) 0
  let bar := wall (pt 0 front 5) y a ∩ wall (pt 3.5 0 5) x 0 ∩ wall (pt (-3.5) 0 5) (-x) 0
  let block := (strip ∪ bar) ∩ wall (pt 0 back 5) (-y) (-a) ∩ Net.box (pt (-9) (-9) 4.25) (pt 9 9 11)
  let shaft := lathe {} (0, 10.5) [.to (1.25 + r, 10.5), .to (1.25 + r, 11), .round (1.25 + r, 11 + r) false (1.25, 11 + r), .to (1.25, 18.75), .to (1, 19), .to (0, 19), .to (0, 10.5)]
  let hole := fun (p way : Pt) (w deep : Float) =>
    lathe (Frame.along p way) (0, -0.3) [.to (w, -0.3), .to (w, deep), .to (0, deep + w / (degF 59).tan), .to (0, -0.3)]
  let bolts := #[1.0, 2, 3, 4, 5, 7, 8, 9, 10, 11].map fun k =>
    let t := degF (30 * k)
    Net.turned (Frame.along (pt (8.75 * t.cos) (8.75 * t.sin) 0) (pt 0 0 1)) (Net.outline #[(0, -0.5), (0.375, -0.5), (0.375, 0.5), (0.75, 0.5), (0.75, 1.5), (0, 1.5)])
  let ends := #[1.0, -1].flatMap fun s =>
    let slot := extruded ⟨pt 0 0 1.8, pt s 0 0, pt 0 s 0, pt 0 0 1⟩ (drawn (8, -0.75) [.to (11, -0.75), .to (11, 0.75), .to (8, 0.75), .round (8, 0) true (8, -0.75)]) 0 1
    #[slot] ++ #[8.0, 9.25].map (fun x => hole (pt (s * x) 0 1.8) (pt 0 0 (-1)) 0.15625 1.2) ++
      #[6.75, 8.125, 9.5].map fun h => hole (pt (s * 3.5) (back + 1 / a.cos + (h - 5) * a.tan) h) (pt (-s) 0 0) 0.21095 1.2
  let marks := glyphs.map fun (p, l) => extruded alongX (drawn p l) 2.42 2.7
  .ok (((body ∪ block ∪ shaft).less (#[bore] ++ bolts ++ ends ++ marks)).scaled 25.4)

end Bench.integration.nist_ctc_05
