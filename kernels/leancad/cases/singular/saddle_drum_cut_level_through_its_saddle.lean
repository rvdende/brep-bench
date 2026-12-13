import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.saddle_drum_cut_level_through_its_saddle

def solid (_ : Unit) : Res Solid := .ok (saddleDrum ∩ halfSpace zAxis 10)

end Bench.singular.saddle_drum_cut_level_through_its_saddle
