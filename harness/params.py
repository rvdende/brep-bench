"""A parameterized case (SPEC.md, "A parameterized case"): its numbers, their ranges, the formulas
of its measures, the probes generated from them, and the secret set drawn from a seed. Standard
library only.

A case's header names its numbers in `[params]`, in order, each with its public value and its
range (`range = [low, high]`, each bound a formula of the numbers before it; open at both ends
unless `closed` says "low", "high" or "both"). `[let]` names quantities of them, and `[volume]`
and `[area]` give each measure as a `formula` of both. `[boundaries]` names, optionally, the
equations where the author expects a kernel's choices to change: each a formula that is zero
there (`zero`), solved by moving one number (`along`), from the public instance or from one with
some numbers set first (`from`).

An instance is the public one with some numbers moved. Each number is held as its place in its
range, a fraction from 0 to 1, so that moving one moves the numbers ranged by it with it: a block
made shorter keeps its bore the same fraction of its width. The probes are generated from this:
each end of each range, each boundary and a nudge either side of it, and each pair of boundaries
met. The secret set is drawn from a seed that no implementation sees."""
import ast
import hashlib
import math
import random

# what a formula may call or name: arithmetic, comparisons, these functions and constants, and
# the numbers and quantities named before it (from #62's families, SPEC.md 1.10)
FUNCTIONS = {
    "sqrt": math.sqrt, "cbrt": math.cbrt, "exp": math.exp, "log": math.log, "abs": abs,
    "min": min, "max": max, "hypot": math.hypot, "floor": math.floor, "ceil": math.ceil,
    "sin": math.sin, "cos": math.cos, "tan": math.tan, "asin": math.asin, "acos": math.acos,
    "atan": math.atan, "atan2": math.atan2, "radians": math.radians, "degrees": math.degrees,
    "sind": lambda a: math.sin(math.radians(a)), "cosd": lambda a: math.cos(math.radians(a)),
    "tand": lambda a: math.tan(math.radians(a)),
}
CONSTANTS = {"pi": math.pi}
OPERATORS = (ast.Expression, ast.BinOp, ast.UnaryOp, ast.Call, ast.Name, ast.Load, ast.Constant,
             ast.Add, ast.Sub, ast.Mult, ast.Div, ast.Pow, ast.USub, ast.UAdd, ast.Mod,
             ast.FloorDiv, ast.Compare, ast.Lt, ast.LtE, ast.Gt, ast.GtE, ast.BoolOp, ast.And,
             ast.Or)

# the nudges either side of a boundary, relative to the number moved
NUDGES = (1e-6,)
# how far in from an end of its range a number is put at that end, as a fraction of the range,
# where the end is open
ENDS = (1e-6, 1e-3)
# how many secret instances a case has, unless its `[secret]` says
SECRET = 16
# the relative distance from a boundary of a secret instance drawn near one: 10^-10 to 10^-2
NEAR = (-10, -2)


def evaluate(formula, names):
    """`formula` (a number, or a string of arithmetic) evaluated with `names` bound: Python's
    arithmetic and comparisons, FUNCTIONS and CONSTANTS, nothing else."""
    if isinstance(formula, (int, float)):
        return float(formula)
    tree = ast.parse(str(formula), mode="eval")
    for node in ast.walk(tree):
        if not isinstance(node, OPERATORS):
            raise ValueError(f"{formula!r}: {type(node).__name__} is not allowed in a formula")
        if isinstance(node, ast.Call) and not (isinstance(node.func, ast.Name)
                                               and node.func.id in FUNCTIONS):
            raise ValueError(f"{formula!r}: only {', '.join(FUNCTIONS)} may be called")
        if isinstance(node, ast.Constant) and not isinstance(node.value, (int, float)):
            raise ValueError(f"{formula!r}: only numbers are allowed")
    scope = {**FUNCTIONS, **CONSTANTS, **names}
    return eval(compile(tree, "<formula>", "eval"), {"__builtins__": {}}, scope)


class Family:
    """A parameterized case's numbers and formulas, read from its header (`meta`)."""

    def __init__(self, cid, meta):
        self.cid = cid
        self.specs = meta["params"]
        self.names = list(self.specs)
        self.lets = meta.get("let", {})
        self.formulas = {k: meta[k]["formula"] for k in ("volume", "area")}
        self.boundaries = meta.get("boundaries", {})
        self.secret_count = meta.get("secret", {}).get("count", SECRET)
        self.public = {n: float(s["value"]) for n, s in self.specs.items()}
        for name, b in self.boundaries.items():
            if b["along"] not in self.specs:
                raise ValueError(f"{cid}: boundary {name} moves {b['along']}, not a number of "
                                 "the case")

    # a number's range, and its place in it

    def bounds(self, name, values):
        low, high = (evaluate(b, values) for b in self.specs[name]["range"])
        return low, high

    def closed(self, name):
        c = self.specs[name].get("closed", "")
        return c in ("low", "both"), c in ("high", "both")

    def outside(self, values):
        """Why `values` are outside the case's ranges, or None."""
        for name in self.names:
            v = values[name]
            low, high = self.bounds(name, values)
            lc, hc = self.closed(name)
            if not ((low <= v if lc else low < v) and (v <= high if hc else v < high)):
                return (f"{name} = {v:.12g} is outside "
                        f"{'[' if lc else '('}{low:.12g}, {high:.12g}{']' if hc else ')'}")
        return None

    def fractions(self, values):
        """Each number's place in its range, from 0 at its low end to 1 at its high."""
        out = {}
        for name in self.names:
            low, high = self.bounds(name, values)
            out[name] = (values[name] - low) / (high - low)
        return out

    def values(self, fractions):
        """The numbers at these places in their ranges, each range from the numbers before it."""
        out = {}
        for name in self.names:
            low, high = self.bounds(name, out)
            out[name] = low + fractions[name] * (high - low)
        return out

    def moved(self, base, **fractions):
        """`base` (numbers) with some numbers moved to new places in their ranges, and the numbers
        ranged by them kept at theirs."""
        f = self.fractions(base)
        f.update(fractions)
        return self.values(f)

    def set(self, base, changes):
        """`base` with numbers set by formulas of it, in order, the numbers after each kept at
        their places in their ranges."""
        out = dict(base)
        for name, formula in changes.items():
            f = self.fractions(out)
            out[name] = evaluate(formula, out)
            low, high = self.bounds(name, out)
            f[name] = (out[name] - low) / (high - low)
            exact = out[name]
            out = self.values(f)
            out[name] = exact  # as the formula gives it, not as its place in its range does
        return out

    # what the case says of an instance

    def quantities(self, values):
        names = dict(values)
        for name, formula in self.lets.items():
            names[name] = evaluate(formula, names)
        return names

    def measures(self, values):
        """The volume and the area at `values`, from the case's formulas."""
        names = self.quantities(values)
        return {k: float(evaluate(f, names)) for k, f in self.formulas.items()}

    # boundaries

    def zero(self, name, values):
        return evaluate(self.boundaries[name]["zero"], self.quantities(values))

    def solve(self, name, base):
        """`base` with the boundary's number moved to where its formula is zero, the nearest such
        place to where it was; None where there is none in its range."""
        along = self.boundaries[name]["along"]
        f0 = self.fractions(base)[along]

        def at(t):
            try:
                v = self.moved(base, **{along: t})
                return self.zero(name, v), v
            except (ValueError, ZeroDivisionError, OverflowError):
                return None, None

        # a scan of the range for the sign changes, then bisection at the one nearest `base`
        steps = 512
        ts = [i / steps for i in range(steps + 1)]
        zs = [at(t)[0] for t in ts]
        brackets = [(ts[i], ts[i + 1]) for i in range(steps)
                    if zs[i] is not None and zs[i + 1] is not None
                    and (zs[i] == 0 or (zs[i] < 0) != (zs[i + 1] < 0))]
        if not brackets:
            return None
        a, b = min(brackets, key=lambda ab: abs((ab[0] + ab[1]) / 2 - f0))
        za = at(a)[0]
        for _ in range(200):
            m = (a + b) / 2
            if m in (a, b):
                break
            zm = at(m)[0]
            if zm is None:
                return None
            if zm == 0:
                a = b = m
                break
            if (zm < 0) == (za < 0):
                a, za = m, zm
            else:
                b = m
        v = at((a + b) / 2)[1]
        if v is None or self.outside(v):
            return None
        # the number itself made exact where the formula gives it: set it again by value
        return v

    def start(self, name):
        """Where a boundary's probes start from: the public instance, with its `from` set."""
        return self.set(self.public, self.boundaries[name].get("from", {}))

    # the probes

    def probes(self):
        """The probes: (name, numbers), the public instance's numbers moved to each end of each
        range, to each boundary and a nudge either side, and to where two boundaries meet. Each
        within the ranges, none twice, none the public instance."""
        out, seen = [], {tuple(self.public[n] for n in self.names)}

        def add(name, values):
            if values is None or self.outside(values):
                return
            key = tuple(values[n] for n in self.names)
            if key in seen:
                return
            seen.add(key)
            out.append((name, values))

        for name in self.names:
            lc, hc = self.closed(name)
            # named by where in its range it is put: "low + 1e-06" is a millionth of the range
            # above its low end
            ends = [(0.0, "low")] if lc else [(e, f"low + {e:g}") for e in ENDS]
            ends += [(1.0, "high")] if hc else [(1 - e, f"high − {e:g}") for e in ENDS]
            for t, said in ends:
                add(f"{name} at {said}", self.moved(self.public, **{name: t}))
        for name, b in self.boundaries.items():
            on = self.solve(name, self.start(name))
            add(f"on {name}", on)
            if on is None:
                continue
            along = b["along"]
            for e in NUDGES:
                for sign, side in ((-1, "−"), (1, "+")):
                    add(f"{name}, {along} × (1 {side} {e:g})",
                        self.set(on, {along: on[along] * (1 + sign * e)}))
        names = list(self.boundaries)
        for i, a in enumerate(names):
            for b in names[i + 1:]:
                add(f"{a} ∩ {b}", self.meet(a, b))
        return out

    def meet(self, a, b):
        """Where boundaries `a` and `b` both hold, found by solving each in turn from `a`'s start;
        None where that does not settle."""
        v = self.start(a)
        for _ in range(50):
            v = self.solve(a, v) if v else None
            v = self.solve(b, v) if v else None
            if v is None:
                return None
            if abs(self.zero(a, v)) <= 1e-12 * max(1.0, *map(abs, v.values())):
                return v
        return None

    # the secret set

    def draw(self, rng):
        """An instance drawn at random: each number where its `draw` says (`uniform` or `log`
        between two formulas of the numbers before it, by default uniform over its range), or at
        its public value with the chance its `keep` gives."""
        for _ in range(1000):
            out = {}
            for name in self.names:
                spec = self.specs[name]
                if rng.random() < spec.get("keep", 0.0):
                    out[name] = self.public[name]
                    continue
                d = spec.get("draw", {})
                if "log" in d:
                    low, high = (evaluate(x, out) for x in d["log"])
                    out[name] = math.exp(rng.uniform(math.log(low), math.log(high)))
                else:
                    low, high = (evaluate(x, out) for x in d.get("uniform", spec["range"]))
                    out[name] = rng.uniform(low, high)
            if not self.outside(out):
                return out
        raise ValueError(f"{self.cid}: no draw within the ranges in 1000 tries")

    def secret(self, seed):
        """The secret set drawn from `seed`: (index, numbers), the same for every kernel. Half drawn
        anywhere, half drawn then moved to a boundary and nudged off it, a random distance."""
        out = []
        for i in range(self.secret_count):
            rng = random.Random(f"{seed}/{self.cid}/{i}")
            v = self.draw(rng)
            if i % 2 == 1 and self.boundaries:
                name = rng.choice(sorted(self.boundaries))
                along = self.boundaries[name]["along"]
                eps = 10 ** rng.uniform(*NEAR) * rng.choice((-1, 1))
                on = self.solve(name, self.set(v, self.boundaries[name].get("from", {})))
                if on is not None:
                    near = self.set(on, {along: on[along] * (1 + eps)})
                    if not self.outside(near):
                        v = near
            out.append((i, v))
        return out


def digest(seed):
    """What the board shows of a seed until it is revealed: its SHA-256, in hex."""
    return hashlib.sha256(seed.encode()).hexdigest()


if __name__ == "__main__":
    # the probes and measures of a case, and, given a seed, its secret set
    import argparse
    import json
    import os
    import sys
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import suite
    ap = argparse.ArgumentParser()
    ap.add_argument("case")
    ap.add_argument("--seed", help="also list the secret set drawn from this seed (a reveal)")
    args = ap.parse_args()
    case = next(c for c in suite.cases(args.case) if c["id"] == args.case)
    fam = case["family"]
    rows = [("public", fam.public)] + fam.probes()
    if args.seed:
        rows += [(f"secret {i}", v) for i, v in fam.secret(args.seed)]
    for name, v in rows:
        m = fam.measures(v)
        print(json.dumps({"name": name, "params": v, **m}))
