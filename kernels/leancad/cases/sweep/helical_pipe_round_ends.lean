import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.helical_pipe_round_ends

def solid (_ : Unit) : Res Net.Shape :=
  let way := fun (t : Float) => helix 10 5 (6 * Net.pi * t)
  let half := fun (p : Frame) => #[0.0, 1.0].map fun s => (⟨fun u v =>
    let a := Net.pi * (u + s); let b := Net.pi / 2 * v; p.at_ (b.sin * a.cos) (b.sin * a.sin) (b.cos), .ball p.o 1⟩ : Skin)
  let tube := Net.carried (parts 6 way) (Net.round 1)
  let a := way 0
  -- (In place of the flat ends.)
  .ok ⟨tube.skins.extract 0 12 ++ half { a with z := -a.z } ++ half (way 1), fun _ => 1, true⟩

end Bench.sweep.helical_pipe_round_ends
