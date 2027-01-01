//! The parts of a sheet that hold no sizes: the title block, the tables, and what lies at the edge.
//! Provenance: port of `sheetOf` in `web/page/read-sheet.js`, of this repository.

use super::areas::turned;
use super::arrows::Arrows;
use super::balloons::Balloons;
use super::frame::{Words, frame_of};
use super::geometry::{Area, box_of, grown, holds};
use super::grids::{grids, rim_of};
use super::ground::Ground;
use super::leaders::leaders_of;
use super::phrases::is_title;
use super::read_texts::item;
use super::run::Run;
use super::speaks::asks_for_shape;
use crate::shapes::Point;

pub struct Parts {
    title: Vec<Area>,
    /// Those with lines of their own. Where only the words look like a title block, a note beside them can be in `title` too.
    lined: Vec<Area>,
    flats: Vec<Area>,
    pub tables: Vec<Area>,
    pub rim: Option<Area>,
    /// That is a frame far from the edge of the page: each text outside of it is told to the person.
    pub inner: bool,
    all: Area,
    pub size: [f64; 2],
}

impl Parts {
    /// A block with steps: what has no line of the block above it stands in the free corner beside it.
    pub fn in_title(&self, at: Point) -> bool {
        self.title.iter().any(|b| holds(*b, at, 1.0))
            && (self.flats.is_empty()
                || self
                    .flats
                    .iter()
                    .any(|f| f[0] - 1.0 < at[0] && f[2] + 1.0 > at[0] && f[1] < at[1] + 1.0))
    }

    /// In the title block for sure: its lines go around the place, and not only words of a title block stand near it (#383).
    pub fn in_lined_title(&self, at: Point) -> bool {
        self.in_title(at) && self.lined.iter().any(|b| holds(*b, at, 0.0))
    }

    pub fn at_edge(&self, at: Point) -> bool {
        match self.rim {
            Some(rim) => !holds(rim, at, -0.2),
            None => !holds(self.all, at, -0.035 * self.size[0].min(self.size[1])),
        }
    }
}

fn joined(list: &[Area]) -> Area {
    let ends = |b: &Area| [[b[0], b[1]], [b[2], b[3]]];
    box_of(&list.iter().flat_map(ends).collect::<Vec<_>>())
}

/// The rows of a title block that is as wide as the sheet's frame, where its long lines make no group: low on the sheet, between two
/// lines from side to side, with a post between its cells and a word of a title block. Notes above them have no such posts.
fn wide_rows(lines: &[[Point; 2]], rim: Area, titles: &[Point]) -> Vec<Area> {
    let high = rim[3] - rim[1];
    let boxes: Vec<Area> = lines.iter().map(|l| box_of(l)).collect();
    let across = |b: &&Area| b[3] - b[1] < 0.4 && b[0] < rim[0] + 2.0 && b[2] > rim[2] - 2.0;
    let mut levels: Vec<f64> = boxes.iter().filter(across).map(|b| b[1]).collect();
    levels.push(rim[3]);
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 2.0);
    let rows = levels.windows(2).map(|w| [rim[0], w[0], rim[2], w[1]]);
    let is_row = |r: &Area| {
        let is_post = |b: &Area| {
            let inside = b[0] > rim[0] + 2.0 && b[2] < rim[2] - 2.0;
            inside && b[2] - b[0] < 0.4 && b[1] < r[1] + 1.0 && b[3] > r[3] - 1.0
        };
        r[1] > rim[1] + 0.72 * high
            && r[3] - r[1] < 0.1 * high
            && boxes.iter().any(is_post)
            && titles.iter().any(|p| holds(*r, *p, 0.0))
    };
    rows.filter(is_row).collect()
}

/// The tables among the groups that look like one. A group with circled numbers and the arrows of a dimension in it is a view:
/// there the circles and their leaders are left out, and it is a table only where it still looks like one. A table has no
/// arrows, and its circled numbers count like its other texts.
fn no_views(
    looks: Vec<Area>,
    lines: &[[Point; 2]],
    words: &[Point],
    [circled, tips]: [&[Point]; 2],
    size: [f64; 2],
) -> Vec<Area> {
    let inside = |b: Area, list: &[Point]| list.iter().filter(|p| holds(b, **p, 1.0)).count();
    let (views, mut tables): (Vec<Area>, Vec<Area>) = looks
        .into_iter()
        .partition(|b| inside(*b, circled) > 0 && inside(*b, tips) >= 2);
    if views.is_empty() {
        return tables;
    }
    for g in grids(lines, size) {
        let [x0, y0, x1, y1] = g.area;
        let within = |v: &Area| holds(*v, [x0, y0], 1.0) && holds(*v, [x1, y1], 1.0);
        if g.rows >= 4 && g.posts >= 3 && inside(g.area, words) >= 6 && views.iter().any(within) {
            tables.push(g.area);
        }
    }
    tables
}

pub fn parts(
    runs: &[Run],
    ground: &Ground,
    turn: [f64; 2],
    balloons: &Balloons,
    arrows: &Arrows,
) -> Parts {
    let up = |p: Point| turned(turn, p);
    let (w, h) = (ground.width, ground.height);
    let all = box_of(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(up));
    let size = [all[2] - all[0], all[3] - all[1]];
    let words: Vec<(&Run, Point, bool)> = runs
        .iter()
        .map(|r| (r, up(r.middle()), is_title(&r.text)))
        .collect();
    let lines: Vec<[Point; 2]> = ground.lines.iter().map(|l| l.ends.map(up)).collect();
    let rim = rim_of(&lines, all, size);
    // A sheet that fills only a part of its page: its frame is the edge, and what lies outside of it is no drawing.
    let is_size = |i: usize| {
        let text = &runs[i].text;
        // A number alone says nothing: a film has one beside its sheet.
        let bare = text.chars().all(|c| c.is_ascii_digit() || ".,".contains(c));
        let main = item(runs, i, None).map(|item| item.main);
        main.is_some_and(|m| m.is_size() && !m.loose && !bare) || asks_for_shape(text)
    };
    let said = || -> Vec<Words> {
        let all = words.iter().enumerate();
        all.map(|(i, x)| Words {
            middle: x.1,
            title: x.2,
            size: is_size(i),
        })
        .collect()
    };
    let paths = || {
        let one = |a| {
            let its = leaders_of(ground, &arrows.ends, a).into_iter().flatten();
            [a.tip].into_iter().chain(its).map(up).collect()
        };
        arrows.all.iter().map(one).collect()
    };
    let frame = match rim {
        Some(_) => None,
        None => frame_of(&lines, &said(), size, paths),
    };
    let (within, share) = frame.map_or((all, 0.06), |f| (f, 0.01));
    let rim = rim.or(frame);
    // The pieces of the sheet's frame touch the title block, and would make one group of both.
    let rimmed = |[a, b]: &[Point; 2]| {
        [0, 1].into_iter().any(|i| {
            let edge = share * size[i];
            (a[i] - b[i]).abs() < 0.4 && (a[i] < within[i] + edge || a[i] > within[i + 2] - edge)
        })
    };
    let titles: Vec<Point> = words.iter().filter(|x| x.2).map(|x| x.1).collect();
    let rows = rim.map_or_else(Vec::new, |rim| wide_rows(&lines, rim, &titles));
    let bare = lines.iter().enumerate();
    let bare = bare.filter(|(i, l)| !rimmed(l) && !balloons.lines.contains(i));
    let bare: Vec<[Point; 2]> = bare.map(|(_, l)| *l).collect();
    let free: Vec<[Point; 2]> = lines.into_iter().filter(|l| !rimmed(l)).collect();
    let (mut title, mut tables, mut flats) = (Vec::new(), Vec::new(), Vec::new());
    for g in grids(&free, size) {
        let b = g.area;
        if (b[2] - b[0]) * (b[3] - b[1]) > 0.45 * size[0] * size[1] {
            continue;
        }
        let inside: Vec<_> = words.iter().filter(|x| holds(b, x.1, 1.0)).collect();
        if inside.iter().filter(|x| x.2).count() >= 2 {
            title.push(b);
            flats.extend(g.flats);
        } else if g.rows >= 4 && g.posts >= 3 && inside.len() >= 6 {
            tables.push(b);
        }
    }
    let of = |circled: bool| -> Vec<Point> {
        let all = words.iter().enumerate();
        all.filter(|(i, _)| balloons.runs.contains(i) == circled)
            .map(|(_, x)| x.1)
            .collect()
    };
    let tips: Vec<Point> = arrows.all.iter().map(|a| up(a.tip)).collect();
    let tables = no_views(tables, &bare, &of(false), [&of(true), &tips], size);
    // What lies between a title block and the sheet's frame belongs to it.
    for b in &mut title {
        for i in 0..4 {
            if let Some(rim) = rim.filter(|rim| (b[i] - rim[i]).abs() < 0.07 * size[i % 2]) {
                b[i] = if i < 2 {
                    b[i].min(rim[i])
                } else {
                    b[i].max(rim[i])
                };
            }
        }
    }
    let lined = [title.clone(), rows].concat();
    // A title block can be made of pieces that do not touch.
    let is_low = |b: &&Area| b[3] > all[1] + 0.72 * size[1];
    let low: Vec<Area> = title.iter().filter(is_low).copied().collect();
    if low.len() > 1 {
        title.push(joined(&low));
    }
    if title.is_empty() {
        // No lines around it: the words themselves, when enough of them stand together in a lower corner.
        let near = words
            .iter()
            .filter(|x| x.2 && x.1[1] > all[1] + 0.7 * size[1]);
        let near: Vec<&Run> = near.map(|x| x.0).collect();
        if near.len() >= 3 {
            let corners: Vec<Point> = near.iter().flat_map(|r| r.corners(0.0).map(up)).collect();
            title.push(grown(box_of(&corners), 6.0));
        }
    }
    Parts {
        title,
        lined,
        flats,
        tables,
        rim,
        inner: frame.is_some(),
        all,
        size,
    }
}
