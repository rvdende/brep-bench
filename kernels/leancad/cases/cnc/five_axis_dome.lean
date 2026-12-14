import cases.util
import LeanKernel.Around
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.five_axis_dome

/-- A shape `n` times round the z axis, the first as it is, `first` degrees round from x. What is nearest to a place tells
of it: each is to be its own mirror image there. -/
def around (n : Nat) (first : Float) (s : Shape) : Shape :=
  let step := 2 * pi / n.real
  let turn := Net.Motion.turn (pt 0 0 0) (pt 0 0 1)
  ⟨(Array.range n).flatMap fun k =>
      let a := step * k.real
      let f : Frame := { x := pt a.cos a.sin 0, y := pt (-a.sin) a.cos 0 }
      s.skins.map fun g => ⟨fun u v => f.put (g.at_ u v), g.form.map f.put⟩,
    fun p => s.side (turn (-step * ((Float.atan2 p.y p.x - degF first) / step).round) p), false⟩

-- The moves between passes are clear of the blank.
def solid (_ : Unit) : Res Net.Shape :=
  let n := fun (l : Float) => pt l.cos 0 l.sin
  -- 1. The bull-nose mill's circles: the height of its tip and their radius.
  let circles := (#[41, 36, 31, 26, 21, 16, 11, 6] : Array Float).flatMap fun z => (Array.range 5).filterMap fun m =>
    let R := (max 0 (1600 - z * z)).sqrt + 9 + 12 * m.real
    if R < 58 then some (z, R) else none
  -- (The finishing takes all they leave a face on, so they need no sheets.)
  let rough : Shape := ⟨#[], fun p =>
    let x := (p.x * p.x + p.y * p.y).sqrt
    circles.foldl (init := 1e300) fun d (z, R) =>
      let w := (x - R).abs; let h := p.z - z
      min d (if h ≥ 2 then w - 8 else if w ≤ 6 then -h else ((w - 6) * (w - 6) + (h - 2) * (h - 2)).sqrt - 2), false⟩
  -- 2. The ball-end mill held at a latitude, in the plane y = 0: all within 4 of its axis from its ball's middle out.
  let mill := fun (p a : Pt) => (p - a.smul (max 44 (p.dot a))).len - 4
  -- How far round the ball from where it touches the dome the next pass takes over, `t` the tangent of half the
  -- angle between them: the `a` with sin a + k cos a = 11 t.
  let until_ := fun (t k : Float) => (11 * t / (1 + k * k).sqrt).asin - k.atan
  let t := (degF 1).tan
  let on := fun (c : Pt) (l a : Float) => c - (n l).smul (4 * a.cos) + pt 0 (4 * a.sin) 0
  let w := let t := (degF 0.5).tan; until_ t t
  let ring := fun (l : Float) => Net.Turned.arc (44 * l.cos, 44 * l.sin) 4 (pi + l - w) (pi + l + w)
  let low := degF 3; let high := degF 75; let foot := (n low).smul 44
  -- A pass to each side of its meridian, as far as half way to the next: its climb, the ball where it starts, and as much
  -- of the circle at latitude 75°, which touches it there.
  let pass : Shape := ⟨(#[1, -1] : Array Float).flatMap fun s => #[
      ⟨fun u v => let l := low + (high - low) * u; on ((n l).smul 44) l (s * v * until_ (t * l.cos) (t * l.cos)), .ring (pt 0 0 0) (pt 0 (-1) 0) 44 4⟩,
      ⟨fun u v => let l := low + degF 42 * u; on foot l (s * v * until_ (t * low.cos) (t * l.cos)), .ball foot 4⟩,
      (ring high).over {} 0 (degF s)],
    fun p => mill p (n (max low (min high (Float.atan2 p.z p.x)))), false⟩
  let ways : Array Pt := (Array.range 16).map fun k => n (degF (75 + k.real))
  let pole : Shape := ⟨((Array.range 14).map fun k => ring (degF (76 + k.real))).push (.arc (0, 44) 4 (-pi / 2) (w - pi / 2)) |>.flatMap (·.skins {}),
    fun p =>
      let q := pt (p.x * p.x + p.y * p.y).sqrt 0 p.z
      ways.foldl (init := 1e300) fun (d : Float) (a : Pt) => min d (mill q a), false⟩
  -- 3. and 4. A seat and its hole, from where each tool's tip stops to its top where it starts.
  let a := Net.Motion.turn (pt 0 0 0) (pt 0 0 1) (degF 15) (n (degF 40))
  let seat := Net.rod (a.smul 38.5) (a.smul 110) 5 ∪
    Net.turned (Frame.along (a.smul 30) a) (Net.outline #[(0, 0), (2.5, 2.5), (2.5, 80), (0, 80)])
  -- All of it is one twelfth turned, its walls half way between the middle of a pass and where the next takes over.
  let a := degF 15.5
  let f : Frame := { x := pt a.cos a.sin 0, y := pt (-a.sin) a.cos 0 }
  .ok ((Net.rod (pt 0 0 0) (pt 0 0 45) 50 \ (rough ∪ around 180 0 pass ∪ pole ∪ around 12 15 seat)).around 12 70 f)

end Bench.cnc.five_axis_dome
