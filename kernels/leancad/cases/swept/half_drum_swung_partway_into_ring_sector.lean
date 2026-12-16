import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.half_drum_swung_partway_into_ring_sector

def solid (_ : Unit) : Res Solid :=
  -- (Led by its flat face, it passes through the ring its section turns in, from before the part to where that face
  -- stops, at 30°.)
    .ok (ringBlock \ (revolve [(9, -1 / 2), (11, -1 / 2), (11, 1 / 2), (9, 1 / 2)]).sector (cosd 30) (sind 30))

end Bench.swept.half_drum_swung_partway_into_ring_sector
