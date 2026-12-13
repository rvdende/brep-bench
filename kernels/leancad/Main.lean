/-
The runner: `brep-bench-leancad CASE OUT.stl [OUT.step]` (SPEC.md, "A runner").
-/
import registry
import benchy.Parts
open LeanKernel

def quote (s : String) : String := "\"" ++ ((s.replace "\\" "\\\\").replace "\"" "\\\"").replace "\n" " " ++ "\""

/-- A decimal, `-1.5e-3`, exactly. -/
def decimal (s : String) : Option Rat := do
  let (m, e) ← match ((s.replace "E" "e").splitOn "e") with
    | [m] => some (m, 0)
    | [m, e] => (if e.startsWith "+" then (e.drop 1).toString else e).toInt?.map (m, ·)
    | _ => none
  let (neg, m) := if m.startsWith "-" then (true, (m.drop 1).toString) else (false, m)
  let (whole, part) ← match m.splitOn "." with
    | [w] => some (w, "")
    | [w, p] => some (w, p)
    | _ => none
  let n ← (whole ++ part).toNat?
  let x : Rat := mkRat n (10 ^ part.length)
  let x := if e ≥ 0 then x * (10 ^ e.toNat : Nat) else x / (10 ^ (-e).toNat : Nat)
  return if neg then -x else x

/-- The numbers of `BREP_BENCH_PARAMS`, a flat JSON object of numbers by name, or why they cannot
be read. -/
def numbers (s : String) : Except String (List (String × Rat)) := do
  let s := (s.trimAscii.toString.replace "{" "").replace "}" ""
  (s.splitOn ",").filter (fun x => !x.trimAscii.toString.isEmpty) |>.mapM fun x =>
    match x.splitOn ":" with
    | [k, v] => match decimal v.trimAscii.toString with
      | some v => .ok ((k.trimAscii.toString.replace "\"" ""), v)
      | none => .error s!"no number: {v}"
    | _ => .error s!"no name and number: {x}"

def main (args : List String) : IO UInt32 := do
  match args with
  | ["--version"] => IO.println "leancad 0.1.0"; return 0
  -- (For finding what went wrong about a place: `--about CASE X Y Z R`.)
  | ["--about", name, x, y, z, r] =>
    let some (_, shape) := shapes.find? (·.1 = name) | IO.eprintln s!"no case {name}"; return 1
    let f := fun (s : String) => Rat.float ((decimal s).getD 0)
    match shape () with
    | .ok s => IO.print (s.about ⟨f x, f y, f z⟩ (f r))
    | .error why => IO.println why
    return 0
  -- (A part of the boat by itself: `--part NAME OUT.step`, or about a place of it.)
  | ["--part", name, out] =>
    let some (_, shape) := Bench.Benchy.partStages.find? (·.1 = name) | IO.eprintln s!"no part {name}"; return 1
    let made ← IO.lazyPure fun _ => (shape ()).step name
    match made with
    | .ok s => IO.FS.writeFile out s
    | .error why => IO.println why
    return 0
  | ["--part", name, x, y, z, r] =>
    let some (_, shape) := Bench.Benchy.partStages.find? (·.1 = name) | IO.eprintln s!"no part {name}"; return 1
    let f := fun (s : String) => Rat.float ((decimal s).getD 0)
    IO.print ((shape ()).about ⟨f x, f y, f z⟩ (f r)); return 0
  | name :: _ :: rest =>
    let of := fun (solid : Unit → Res Solid) (_ : Unit) => (solid ()).bind (·.step name)
    let step : Unit → Res String ← match registry.find? (·.1 = name), parameterized.find? (·.1 = name), shapes.find? (·.1 = name) with
      | some (_, solid), _, _ => pure (of solid)
      | _, _, some (_, shape) => pure fun _ => (shape ()).bind (·.step name)
      | none, some (_, make), _ =>
        match numbers ((← IO.getEnv "BREP_BENCH_PARAMS").getD "") with
        | .ok l => pure <| of fun _ => make fun k own => ((l.find? (·.1 = k)).map (·.2)).getD own
        | .error why => IO.eprintln s!"BREP_BENCH_PARAMS: {why}"; return 1
      | none, none, none => IO.eprintln s!"no case {name}"; return 1
    let some out := rest.head? | IO.eprintln "this kernel answers in STEP: OUT.step is wanted"; return 1
    let start ← IO.monoNanosNow
    let made ← IO.lazyPure fun _ => step ()
    match made with
    | .error why =>
      let spent := (← IO.monoNanosNow) - start
      -- (The place by itself, that one reason is the same in every case.)
      let (why, place) := match why.splitOn " { x := " with
        | [one] => (one, "")
        | one :: rest => ((one.dropEndWhile fun c => c != ' ').trimAsciiEnd.toString, "{ x := " ++ " { x := ".intercalate rest)
        | [] => (why, "")
      let why := if why.endsWith "," then (why.dropEnd 1).toString else why
      IO.println ("{\"status\": \"refused\", \"reason\": " ++ quote why ++ ", \"at\": " ++ quote place ++ ", \"seconds\": " ++ toString spent ++ "e-9}")
    | .ok text =>
      IO.FS.writeFile out text
      let spent := (← IO.monoNanosNow) - start
      IO.println ("{\"status\": \"ok\", \"seconds\": " ++ toString spent ++ "e-9}")
    return 0
  | _ => IO.eprintln "CASE OUT.stl [OUT.step]"; return 1
