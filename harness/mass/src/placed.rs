//! Where a file's solids are placed. An assembly defines a part once, in the part's own frame,
//! and places it as often as it is used: by an occurrence (a
//! CONTEXT_DEPENDENT_SHAPE_REPRESENTATION, whose relationship carries the part's representation
//! into the assembly's) or by a MAPPED_ITEM among the assembly's items. An assembly may be placed
//! in another in its turn, so where a solid is, is every way up from it to a representation that
//! nothing places.
use crate::curve::Frame;
use crate::geom::*;
use crate::model::Model;
use crate::py::*;
use crate::step::{Val, part};
use std::collections::HashMap;

/// A rigid motion: where it takes the origin and the three axes.
#[derive(Clone, Copy)]
pub struct Pose {
    o: V3,
    axes: [V3; 3],
}

impl Pose {
    const STILL: Pose = Pose {
        o: [0.0; 3],
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };

    /// The motion that takes one frame to another.
    fn between(from: &Frame, to: &Frame) -> Pose {
        let turned = |k: usize| lin3(from.x[k], to.x, from.y[k], to.y, from.z[k], to.z);
        let mut p = Pose {
            o: [0.0; 3],
            axes: [turned(0), turned(1), turned(2)],
        };
        p.o = sub(to.o, p.turn(from.o));
        p
    }

    fn turn(&self, v: V3) -> V3 {
        lin3(v[0], self.axes[0], v[1], self.axes[1], v[2], self.axes[2])
    }

    pub fn point(&self, p: V3) -> V3 {
        add(self.o, self.turn(p))
    }

    /// `inner`, and then this.
    fn after(&self, inner: &Pose) -> Pose {
        Pose {
            o: self.point(inner.o),
            axes: inner.axes.map(|a| self.turn(a)),
        }
    }

    /// A symmetric tensor, turned.
    pub fn tensor(&self, t: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        // (its rows turned, and then its columns)
        let rows = t.map(|r| self.turn(r));
        let turned = [0, 1, 2].map(|j| self.turn([rows[0][j], rows[1][j], rows[2][j]]));
        [0, 1, 2].map(|i| [0, 1, 2].map(|j| turned[j][i]))
    }
}

/// A shape representation: its number, its items and its context.
struct Shape {
    id: u64,
    items: Vec<Val>,
    context: Val,
}

/// One shape placed in another, by the frame of each that is laid on the other's.
struct Use {
    part: usize,
    whole: usize,
    from: Val,
    to: Val,
}

struct Shapes<'a> {
    m: &'a Model,
    list: Vec<Shape>,
    /// For each shape the first of those it is one with: a SHAPE_REPRESENTATION_RELATIONSHIP
    /// without a transformation says that two are of one thing in one frame.
    same: Vec<usize>,
    uses: Vec<Use>,
}

/// As many placements of one solid as are followed, and as deep.
const MANY: usize = 100_000;
const DEEP: usize = 1_000;

impl<'a> Shapes<'a> {
    /// What cannot be read here is left out: it is of no solid, or the solid is measured as it
    /// stands. A placement that is used, and cannot be read, is an error (`poses`).
    fn new(m: &'a Model) -> Shapes<'a> {
        let named = |name: &'static str| {
            let of = move |e: &&crate::step::Entity| e.names.iter().any(|n| n == name);
            m.entities.list.iter().filter(of).map(|e| e.id)
        };
        let mut list = Vec::new();
        for e in &m.entities.list {
            if !e.names.iter().any(|n| n.ends_with("SHAPE_REPRESENTATION")) {
                continue;
            }
            if let Ok(Some((items, context))) = m.representation(e.id) {
                list.push(Shape {
                    id: e.id,
                    items,
                    context,
                });
            }
        }
        let index: HashMap<u64, usize> = list.iter().enumerate().map(|(i, s)| (s.id, i)).collect();
        let at = |r: &Val| match r {
            Val::Ref(id) => index.get(id).copied(),
            _ => None,
        };
        let mut s = Shapes {
            m,
            same: (0..list.len()).collect(),
            list,
            uses: Vec::new(),
        };

        // the two representations a relationship relates
        let related = |id: u64| -> R<Option<(usize, usize)>> {
            let a = m.args_of(id)?;
            let Some(v) = part(&a, "REPRESENTATION_RELATIONSHIP")
                .or_else(|| part(&a, "SHAPE_REPRESENTATION_RELATIONSHIP"))
            else {
                return Ok(None);
            };
            Ok(at(v.at(2)?).zip(at(v.at(3)?)))
        };
        for id in named("SHAPE_REPRESENTATION_RELATIONSHIP") {
            let Ok(a) = m.args_of(id) else { continue };
            if part(&a, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION").is_some() {
                continue;
            }
            if let Ok(Some((a, b))) = related(id) {
                let (a, b) = (s.same[a], s.same[b]);
                s.same.iter_mut().filter(|c| **c == b).for_each(|c| *c = a);
            }
        }

        // the shapes of each product definition
        let defined = |r: &Val| -> R<Val> { Ok(m.one(r)?.at(2)?.clone()) };
        let mut shapes_of: Vec<(Val, usize)> = Vec::new();
        for id in named("SHAPE_DEFINITION_REPRESENTATION") {
            let read = || -> R<_> {
                let a = m.one(&Val::Ref(id))?;
                Ok((defined(a.at(0)?)?, at(a.at(1)?)))
            };
            if let Ok((product, Some(shape))) = read() {
                shapes_of.push((product, shape));
            }
        }
        for id in named("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION") {
            let read = || -> R<Option<Use>> {
                let a = m.one(&Val::Ref(id))?;
                let Val::Ref(relation) = a.at(0)? else {
                    return Ok(None);
                };
                let Some((one, other)) = related(*relation)? else {
                    return Ok(None);
                };
                let ra = m.args_of(*relation)?;
                let Some(with) = part(&ra, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION")
                else {
                    return Ok(None);
                };
                let t = m.one(with.at(0)?)?;
                let (from, to) = (t.at(2)?.clone(), t.at(3)?.clone());
                // the part is the relationship's first, as most writers have it, but where the
                // occurrence (NEXT_ASSEMBLY_USAGE_OCCURRENCE) says it is the second
                let product = m.one(&defined(a.at(1)?)?)?.at(4)?.clone();
                let is_part = |k: usize| {
                    let of = |(p, shape): &(Val, usize)| {
                        matches!((p, &product), (Val::Ref(p), Val::Ref(q)) if p == q)
                            && s.same[*shape] == s.same[k]
                    };
                    shapes_of.iter().any(of)
                };
                Ok(Some(if is_part(other) && !is_part(one) {
                    Use {
                        part: other,
                        whole: one,
                        from: to,
                        to: from,
                    }
                } else {
                    Use {
                        part: one,
                        whole: other,
                        from,
                        to,
                    }
                }))
            };
            if let Ok(Some(u)) = read() {
                s.uses.push(u);
            }
        }
        for whole in 0..s.list.len() {
            for item in &s.list[whole].items {
                let read = || -> R<Option<Use>> {
                    let a = m.one(item)?;
                    if !a.is("MAPPED_ITEM") {
                        return Ok(None);
                    }
                    let map = m.one(a.at(1)?)?;
                    let (from, to) = (map.at(0)?.clone(), a.at(2)?.clone());
                    Ok(at(map.at(1)?).map(|part| Use {
                        part,
                        whole,
                        from,
                        to,
                    }))
                };
                if let Ok(Some(u)) = read() {
                    s.uses.push(u);
                }
            }
        }
        let same = &s.same;
        s.uses.retain(|u| same[u.part] != same[u.whole]);
        s
    }

    /// The file is read in one unit of length (`Model::length`): a shape that is in another is
    /// not measured wrongly.
    fn in_one_unit(&self, shape: usize) -> R<()> {
        match self.m.units_of(&self.list[shape].context)? {
            Some((length, _)) if length != self.m.length => {
                unsupported("an assembly in more than one unit of length")
            }
            _ => Ok(()),
        }
    }

    /// Every place the shapes one with `of` are in; none where nothing places them. `below` is
    /// what was followed up to them.
    fn poses(&self, of: usize, below: &mut Vec<usize>) -> R<Vec<Pose>> {
        if below.contains(&of) {
            return unsupported("a part placed within itself");
        }
        if below.len() >= DEEP {
            return unsupported(format!("assemblies more than {} deep", DEEP));
        }
        below.push(of);
        let mut out = Vec::new();
        for u in self.uses.iter().filter(|u| self.same[u.part] == of) {
            self.in_one_unit(u.part)?;
            self.in_one_unit(u.whole)?;
            let here = Pose::between(&self.m.frame(&u.from)?, &self.m.frame(&u.to)?);
            let wholes = self.poses(self.same[u.whole], below)?;
            if wholes.is_empty() {
                out.push(here);
            }
            out.extend(wholes.iter().map(|w| w.after(&here)));
            if out.len() > MANY {
                return unsupported(format!("a part placed more than {} times", MANY));
            }
        }
        below.pop();
        Ok(out)
    }
}

/// Where each of `solids` is placed, as often as it is; None where the file places none of them,
/// and each is where it is defined.
pub fn placed(m: &Model, solids: &[u64]) -> R<Option<Vec<Vec<Pose>>>> {
    const PLACING: [&str; 2] = ["CONTEXT_DEPENDENT_SHAPE_REPRESENTATION", "MAPPED_ITEM"];
    let places = |e: &crate::step::Entity| e.names.iter().any(|n| PLACING.contains(&n.as_str()));
    if !m.entities.list.iter().any(places) {
        return Ok(None);
    }
    let shapes = Shapes::new(m);
    let mut out = Vec::with_capacity(solids.len());
    for solid in solids {
        let holds = |s: &Shape| {
            s.items
                .iter()
                .any(|i| matches!(i, Val::Ref(r) if r == solid))
        };
        let mut of: Vec<usize> = Vec::new();
        for (k, s) in shapes.list.iter().enumerate() {
            if holds(s) && !of.contains(&shapes.same[k]) {
                of.push(shapes.same[k]);
            }
        }
        let mut poses = Vec::new();
        for of in of {
            poses.extend(shapes.poses(of, &mut Vec::new())?);
        }
        out.push(poses);
    }
    if out.iter().all(|p| p.is_empty()) {
        return Ok(None);
    }
    for (k, s) in shapes.list.iter().enumerate() {
        if s.items
            .iter()
            .any(|i| matches!(i, Val::Ref(r) if solids.contains(r)))
        {
            shapes.in_one_unit(k)?;
        }
    }
    for poses in out.iter_mut().filter(|p| p.is_empty()) {
        poses.push(Pose::STILL);
    }
    Ok(Some(out))
}
