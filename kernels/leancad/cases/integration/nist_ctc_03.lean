import cases.util
open LeanKernel Solid Bench

namespace Bench.integration.nist_ctc_03

-- NIST's bracket: a sheet 1.90754 thick bent to inside radii of 6.35, from the sizes read off its reference.
def solid (_ : Unit) : Res Solid := do
  let T : Surd := 1.90754; let R : Surd := 6.35; let Q := R + T
  let (y1, y2, y3, y4, y5) : Surd × Surd × Surd × Surd × Surd := (43.47972, 58.08726, 426.38726, 440.9948, 485.4448)
  let (ya, yb) : Surd × Surd := (59.98972, 425.45508)
  let shelf : Surd := 76.2; let z2 := shelf - R; let notch : Surd := 57.27954
  let hat ← onYZ (hatSection 0 y1 y2 y3 y4 y5 0 shelf T R (-241.3) 0)
  let corners := [((-8.89 : Surd), (10 : Surd)), (-251.3, -232.41)].flatMap fun (a, b) =>
    [block (vec a (-10) notch) (vec b ya 100), block (vec a yb notch) (vec b 500 100)]
  let feet := [((0 : Surd), (1 : Surd)), (y5, -1)].flatMap fun (e, s) =>
    let at_ := fun (x d : Surd) => ((x, e + s * d) : P2)
    [((0 : Surd), (-1 : Surd)), (-241.3, 1)].map (fun (c, s) => extrude [at_ (c + s * 12.7) 0, at_ c 12.7, at_ (c - s * 5) 12.7, at_ (c - s * 5) (-5), at_ (c + s * 12.7) (-5)] (-5) 5) ++
    [outlined (at_ (-57.15) (-5)) [.to (at_ (-57.15) 25.4), .arc (at_ (-63.5) 25.4) true (at_ (-63.5) 31.75), .to (at_ (-177.8) 31.75),
      .arc (at_ (-177.8) 25.4) true (at_ (-184.15) 25.4), .to (at_ (-184.15) (-5)), .to (at_ (-57.15) (-5))] (-5) 5] ++
    [(-19.05 : Surd), -222.25].map fun x => drill x (e + s * 19.05) 5.5626 (-5) 5
  let mouths := [((-184.15 : Surd), (-1 : Surd)), (-57.15, 1)].map fun (x, s) => mouthRound x y5 s (-1) R
  let openings := [(96.774 : Surd), 141.224, 185.674, 230.124].map (fun y => drill (-38.1) y 7.9375 70 90) ++
    [drill (-63.0174) 331.5208 19.05 70 90, drill (-151.9174) 356.9208 25.4 70 90] ++
    [(-126.5174 : Surd), -190.0174].flatMap fun x => [block (vec (x - 9.525) 122.0724 70) (vec (x + 9.525) 210.9724 90),
      drill x 122.0724 9.525 70 90, drill x 210.9724 9.525 70 90]
  let hat := cuts hat (corners ++ feet ++ mouths ++ openings)
  let axis := shelf + T + R
  let up ← onXZ (outlined (-241.3, shelf) [.to (-241.3, shelf + T), .arc (-241.3, axis) true (-241.3 - R, axis), .to (-241.3 - R, 128.90754),
    .to (-241.3 - Q, 128.90754), .to (-241.3 - Q, axis), .arc (-241.3, axis) true (-241.3, shelf)] ya yb)
  let clips ← [(ya, (1 : Surd)), (yb, -1)].mapM fun (e, s) =>
    onYZ (extrude [(e, 103.50754), (e + s * 25.4, 128.90754), (e + s * 25.4, 135), (e - s * 5, 135), (e - s * 5, 103.50754)] (-255) (-243))
  let bend ← onXZ (outlined (0, shelf) [.arc (0, axis) true (Q, axis), .to (R, axis), .arc (0, axis) true (0, shelf + T), .to (0, shelf)] ya yb)
  let (low, high, top, corner) : Surd × Surd × Surd × Surd := (100.96754, 116.20754, 113.56594, 103.50754)
  let wall ← onYZ (outlined (ya, axis) [.to (ya, corner), .arc (72.68972, corner) true (72.68972, high), .to (102.38486, high), .to (117.62486, low),
    .to (181.12486, low), .to (181.12486, top), .to (308.12486, top), .to (308.12486, low), .to (371.62486, low), .to (386.86486, high),
    .to (412.75508, high), .arc (412.75508, corner) true (yb, corner), .to (yb, axis), .to (ya, axis)] R Q)
  let h := root 2 / 2; let cx := Q + R
  let length := (53.402246443 - (cx - R * h)) / h
  let holes := (31.8496317525803, 244.62486, 139.788287874081, 13.5255) :: [((20.6225155499747 : Surd), (131.258840610256 : Surd)), (43.0731558527373, 153.709480913018)].flatMap fun (x, z) =>
    [(225.57486 : Surd), 263.67486].map fun y => (x, y, z, (2.38125 : Surd))
  let tab ← leaningTab cx top T R 181.12486 308.12486 length 12.7 (holes.map fun (x, y, z, r) => (vec x y z, r))
  return unions [hat, cuts up clips, bend, wall, tab]

end Bench.integration.nist_ctc_03
