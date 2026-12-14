import cases.util
import cases.benchy_boat
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.integration.benchy

-- The boat from its measured nets, outlines and planes (`benchy/`, `cases/benchy_boat.lean`).
def solid (_ : Unit) : Res Net.Shape := .ok (Bench.Benchy.boat ())

end Bench.integration.benchy
