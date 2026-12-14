import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.parts.star_handle

def solid (_ : Unit) : Res Net.Shape :=
  -- The tips' circles and the fillets' between them, the outline to the other side of these.
  let circles := (Array.range 4).flatMap fun q =>
    let at_ := fun (r a : Float) => (r * (degF a).cos, r * (degF a).sin)
    #[(at_ 33.1 (90 * q.real), 4.0), (at_ 15.9 (90 * q.real + 45), -3.0)]
  -- Drawn in (z, x), and up along y.
  Net.drafted ⟨pt 0 0 0, pt 0 0 1, pt 1 0 0, pt 0 1 0⟩ (Net.belted circles) 0 12 0 (degF 2)

end Bench.parts.star_handle
