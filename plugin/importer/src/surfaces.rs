//! The faces of a part without their ends, and where a line or a circle runs through one.
//! Provenance: original code; the geometry of planes, cylinders and cones, as in any schoolbook.

use crate::meet::meet;
use crate::path::{Path, SAME, at_axis, dot, go, roots, turns, unit};
use crate::solid::{P3, Shape, Side, Solid, others};

#[derive(Clone, Copy, Debug)]
pub enum Surface {
    /// All places p with `normal` · p = `at`.
    Plane { normal: P3, at: f64 },
    /// Around a line along `axis`, which stands at `centre` in the two other axes.
    Round {
        axis: usize,
        centre: [f64; 2],
        radius: f64,
    },
    /// Around such a line: at a place `p` along it its radius is `start` + `grow` * p.
    Cone {
        axis: usize,
        centre: [f64; 2],
        start: f64,
        grow: f64,
    },
}

impl Surface {
    /// How far a place is from it, about.
    pub fn off(&self, p: P3) -> f64 {
        self.beyond(p).abs()
    }

    /// The same with a sign: greater than 0 on one side of it, less on the other.
    pub fn beyond(&self, p: P3) -> f64 {
        let far = |axis: usize, centre: [f64; 2]| {
            let [a, b] = others(axis);
            (p[a] - centre[0]).hypot(p[b] - centre[1])
        };
        match *self {
            Surface::Plane { normal, at } => dot(normal, p) - at,
            Surface::Round {
                axis,
                centre,
                radius,
            } => far(axis, centre) - radius,
            Surface::Cone {
                axis,
                centre,
                start,
                grow,
            } => far(axis, centre) - start - grow * p[axis],
        }
    }

    /// The way straight out of it at a place on it.
    pub fn normal(&self, p: P3) -> P3 {
        let one = |v: P3| {
            let long = dot(v, v).sqrt().max(1e-12);
            v.map(|n| n / long)
        };
        match *self {
            Surface::Plane { normal, .. } => normal,
            Surface::Round { axis, centre, .. } => {
                let [a, b] = others(axis);
                one(at_axis([p[a] - centre[0], p[b] - centre[1]], axis, 0.0))
            }
            Surface::Cone {
                axis, centre, grow, ..
            } => {
                let [a, b] = others(axis);
                let out = [p[a] - centre[0], p[b] - centre[1]];
                one(at_axis(out, axis, -grow * out[0].hypot(out[1])))
            }
        }
    }

    /// Where a path runs through it. A path that lies in it gives nothing, or places that are no harm.
    pub fn on(&self, path: &Path) -> Vec<f64> {
        match (*self, *path) {
            (Surface::Plane { normal, at }, Path::Line { from, way }) => {
                let by = dot(normal, way);
                if by.abs() < 1e-12 {
                    return Vec::new();
                }
                vec![(at - dot(normal, from)) / by]
            }
            (
                Surface::Round {
                    axis,
                    centre,
                    radius,
                },
                Path::Line { from, way },
            ) => {
                let [a, b] = others(axis);
                let (u, v) = (from[a] - centre[0], from[b] - centre[1]);
                roots(
                    way[a] * way[a] + way[b] * way[b],
                    u * way[a] + v * way[b],
                    u * u + v * v - radius * radius,
                )
            }
            (
                Surface::Cone {
                    axis,
                    centre,
                    start,
                    grow,
                },
                Path::Line { from, way },
            ) => {
                let [a, b] = others(axis);
                let (u, v) = (from[a] - centre[0], from[b] - centre[1]);
                let (r, more) = (start + grow * from[axis], grow * way[axis]);
                roots(
                    way[a] * way[a] + way[b] * way[b] - more * more,
                    u * way[a] + v * way[b] - r * more,
                    u * u + v * v - r * r,
                )
            }
            (
                Surface::Plane { normal, at },
                Path::Circle {
                    axis,
                    centre,
                    radius,
                },
            ) => {
                let [a, b] = others(axis);
                let rest = at - dot(normal, centre);
                turns(radius * normal[a], radius * normal[b], rest)
            }
            (
                Surface::Round {
                    axis: its,
                    centre: middle,
                    radius: r,
                },
                Path::Circle {
                    axis,
                    centre,
                    radius,
                },
            ) => {
                let [a, b] = others(axis);
                if its == axis {
                    let (u, v) = (centre[a] - middle[0], centre[b] - middle[1]);
                    let w = (r * r - radius * radius - u * u - v * v) / 2.0;
                    return turns(radius * u, radius * v, w);
                }
                // Seen along its own axis the circle is a straight line: at `axis` it stays where it is.
                let two = others(its);
                let mine = usize::from(two[1] != axis);
                let off = centre[axis] - middle[1 - mine];
                let half = r * r - off * off;
                if half < 0.0 {
                    return Vec::new();
                }
                let along = two[mine];
                let way = if along == a { [1.0, 0.0] } else { [0.0, 1.0] };
                let to = |s: f64| middle[mine] + s * half.sqrt() - centre[along];
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| turns(radius * way[0], radius * way[1], to(s)))
                    .collect()
            }
            (
                Surface::Cone {
                    axis: its,
                    centre: middle,
                    start,
                    grow,
                },
                Path::Circle { axis, centre, .. },
            ) if its == axis => {
                // There the cone is as wide as this round.
                let round = Surface::Round {
                    axis,
                    centre: middle,
                    radius: (start + grow * centre[axis]).abs(),
                };
                round.on(path)
            }
            (
                Surface::Cone {
                    axis,
                    centre,
                    start,
                    grow,
                },
                Path::Circle { .. },
            ) => {
                let [a, b] = others(axis);
                path.changes(&|p| {
                    (p[a] - centre[0]).hypot(p[b] - centre[1]) > start + grow * p[axis]
                })
            }
        }
    }

    fn same(&self, other: &Surface) -> bool {
        match (*self, *other) {
            (Surface::Plane { normal: a, at: p }, Surface::Plane { normal: b, at: q }) => {
                let way = dot(a, b);
                way.abs() > 1.0 - 1e-12 && (p - q * way.signum()).abs() < SAME
            }
            (
                Surface::Round {
                    axis: a,
                    centre: p,
                    radius: r,
                },
                Surface::Round {
                    axis: b,
                    centre: q,
                    radius: s,
                },
            ) => a == b && (r - s).abs() < SAME && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME,
            (
                Surface::Cone {
                    axis: a,
                    centre: p,
                    start: r,
                    grow: g,
                },
                Surface::Cone {
                    axis: b,
                    centre: q,
                    start: s,
                    grow: h,
                },
            ) => {
                let even = (r - s).abs() < SAME && (g - h).abs() < 1e-9;
                even && a == b && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME
            }
            _ => false,
        }
    }
}

/// All faces of a part, each once.
pub fn surfaces(solid: &Solid) -> Vec<Surface> {
    let mut out: Vec<Surface> = Vec::new();
    let mut add = |s: Surface| {
        if !out.iter().any(|o| o.same(&s)) {
            out.push(s);
        }
    };
    let flat = |axis: usize, at: f64| Surface::Plane {
        normal: unit(axis),
        at,
    };
    for (shape, _) in &solid.shapes {
        match shape {
            Shape::Half { axis, at, .. } => add(flat(*axis, *at)),
            Shape::Long { axis, sides, reach } => {
                let near = |at: &&f64| at.abs() < 1e8;
                reach
                    .iter()
                    .filter(near)
                    .for_each(|at| add(flat(*axis, *at)));
                for side in sides {
                    match *side {
                        Side::Line(p, q) => {
                            let (u, v) = (q[0] - p[0], q[1] - p[1]);
                            let long = u.hypot(v);
                            if long > SAME {
                                let normal = at_axis([v / long, -u / long], *axis, 0.0);
                                let at = dot(normal, at_axis(p, *axis, 0.0));
                                add(Surface::Plane { normal, at });
                            }
                        }
                        Side::Arc { centre, radius, .. } => add(Surface::Round {
                            axis: *axis,
                            centre,
                            radius,
                        }),
                    }
                }
            }
            Shape::Around(sides) => {
                for side in sides {
                    let Side::Line(p, q) = *side else { continue };
                    if p[1].max(q[1]) < SAME {
                        continue; // the axis itself
                    }
                    if (p[0] - q[0]).abs() < SAME {
                        add(flat(0, p[0]));
                    } else if (p[1] - q[1]).abs() < SAME {
                        add(Surface::Round {
                            axis: 0,
                            centre: [0.0, 0.0],
                            radius: p[1],
                        });
                    } else {
                        // Behind its tip a cone goes on as another one, which is no face: its lines are cut there.
                        [p, q]
                            .iter()
                            .filter(|end| end[1] < SAME)
                            .for_each(|end| add(flat(0, end[0])));
                        let grow = (q[1] - p[1]) / (q[0] - p[0]);
                        add(Surface::Cone {
                            axis: 0,
                            centre: [0.0, 0.0],
                            start: p[1] - grow * p[0],
                            grow,
                        });
                    }
                }
            }
            Shape::Mouth {
                axis,
                centre,
                start,
                grow,
                reach,
            } => {
                reach.iter().for_each(|at| add(flat(*axis, *at)));
                add(Surface::Cone {
                    axis: *axis,
                    centre: *centre,
                    start: *start,
                    grow: *grow,
                });
            }
        }
    }
    out
}

/// The lines on a surface along which it turns away from an eye that looks along `way`.
pub fn outline(surface: &Surface, way: usize) -> Vec<Path> {
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } if axis != way => {
            let side = 3 - axis - way;
            let middle = at_axis(centre, axis, 0.0);
            let line = |s: f64| Path::Line {
                from: go(middle, unit(side), s * radius),
                way: unit(axis),
            };
            vec![line(-1.0), line(1.0)]
        }
        Surface::Cone { axis, centre, .. } if way != axis => {
            let through = Surface::Plane {
                normal: unit(way),
                at: at_axis(centre, axis, 0.0)[way],
            };
            meet(&through, surface).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// The straight line on a round surface at this turn, as `Path::Circle` counts it.
pub fn ruling(surface: &Surface, turn: f64) -> Option<Path> {
    let (sin, cos) = turn.sin_cos();
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } => {
            let at = [centre[0] + radius * cos, centre[1] + radius * sin];
            Some(Path::Line {
                from: at_axis(at, axis, 0.0),
                way: unit(axis),
            })
        }
        Surface::Cone {
            axis,
            centre,
            start,
            grow,
        } => {
            let long = (1.0 + grow * grow).sqrt();
            let out = at_axis([cos, sin], axis, 0.0);
            Some(Path::Line {
                from: go(at_axis(centre, axis, 0.0), out, start),
                way: go(unit(axis), out, grow).map(|n| n / long),
            })
        }
        Surface::Plane { .. } => None,
    }
}
