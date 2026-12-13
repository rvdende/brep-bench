import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.shell.prolate_spheroid_hollowed

def solid (_ : Unit) : Res Net.Shape := .ok (spheroidShell 3 6 1)

end Bench.shell.prolate_spheroid_hollowed
