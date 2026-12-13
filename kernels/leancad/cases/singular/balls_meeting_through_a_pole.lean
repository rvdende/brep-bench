import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.balls_meeting_through_a_pole

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∪ ball (vec 4.8 0 3.6) 5)

end Bench.singular.balls_meeting_through_a_pole
