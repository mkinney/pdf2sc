//! What the person is told when the sheet is there and no part.
//! Provenance: original code; moved out of report.rs.

use super::{From, Report, Said};
use crate::brief::brief;
use crate::doubts::FROM_DRAWN;
use crate::kept::{self, Kept};
use crate::one_or_several;
use crate::part::Why;
use crate::points::{ABOUT, LEFT, LOOK, ROW};
use crate::several;
use crate::thick;
use crate::thoughts::{behind_words, large, thoughts};
use crate::unread::unread;
use crate::words::{Next, plain};
use pdf2sc_reader::sizes::Topic;

/// Letters of a text of the sheet in its row.
const TEXT: usize = 120;

impl Report {
    /// The sheet is there, and no part: why, and what to do. `said`: when the sizes were read. `kept`: what is there instead.
    pub fn no_part(&mut self, why: &Why, said: Option<&Said>, mut kept: Kept) {
        let (mut reason, next) = plain(&why.rule);
        let unread = unread(&self.asides);
        let material = said.and_then(|s| s.material.as_ref());
        let thick = thick::named(&mut reason, &self.asides, material);
        // In a wrong unit a good sheet can give no part, and the reason alone would send the person to the wrong place.
        let against = self.against.take();
        let can_be_why = against.as_ref().is_some_and(|a| a.can_be_why);
        let if_right = can_be_why.then(|| format!("If the unit is right: {}", next.said()));
        let if_same = kept.drawn.is_some().then(|| {
            let next = kept::of_a_file(next);
            format!("If the view that was set in line shows the same part: {next}")
        });
        let if_right = if_right.or(if_same).unwrap_or_default();
        // The numbers of the views are those on the drawing, not those after one of them was moved.
        let own = why.about.split("; on the sheet are ").next();
        let own = own.filter(|about| !about.starts_with("on the sheet are "));
        let own = own.unwrap_or_default();
        let whole = match kept.drawn {
            Some(_) => own,
            None => &why.about,
        };
        let more = [whole, &why.more, &if_right, next.more()].map(str::trim);
        let more: Vec<&str> = more.into_iter().filter(|m| !m.is_empty()).collect();
        self.add(
            LEFT,
            "part",
            &format!("No part: {reason}."),
            &more.join(" "),
        );
        // The first row says why there is no part.
        self.points.last(FROM_DRAWN);
        self.aside(|topic| topic == Topic::Drawn);
        let (mut line, mut next) = (String::new(), next);
        if why.rule == several::SEVERAL {
            line = several::LINE.into();
        }
        if let Some(against) = against {
            line += &format!(" {}", against.line);
            if can_be_why {
                next = Next::Other("open this file again and check its Unit");
            }
            let more = format!(
                "{} If you did not mean to choose it, open the drawing again with the Unit \"From the drawing\".",
                against.whole
            );
            self.add(LOOK, "unit", &against.row(), &more);
            kept.unit = None;
            kept.other_unit = !can_be_why;
        }
        let of_a_file = self.from == From::File;
        let is_new = |row: &&[String; 2]| {
            let has_sketch_row = row[0] == one_or_several::ROW && !kept.of_views.is_empty();
            !has_sketch_row && kept.assumed.iter().all(|k| k[0] != row[0])
        };
        let more = said.into_iter().flat_map(Said::assumed).filter(is_new);
        for [row, more] in kept.assumed.iter().chain(more) {
            self.add(LOOK, "drawing", row, more);
        }
        if let Some(drawn) = &kept.drawn {
            next = Next::Other("look below whether the view that was set in line is of this part");
            let row = "Is it of another part? Open this again and type which views to use";
            self.add(LOOK, "drawing", row, &format!("{}.", large(drawn)));
            for row in thoughts(drawn, ROW) {
                self.add(LOOK, ABOUT, &row, "");
            }
        }
        // A list of all views is no row, but for a file: its form asks for their numbers.
        for row in behind_words("Look here: ", if of_a_file { whole } else { own }, ROW) {
            self.add(LOOK, ABOUT, &row, "");
        }
        self.typed();
        for (code, row, more) in kept.rows() {
            self.add(LOOK, code, &row, more);
        }
        if of_a_file {
            self.left(&kept.not);
        }
        // A size that was found and cannot be used can be the very one that the part needs.
        if let Some(said) = said {
            self.unused(said, None);
        }
        for text in &unread {
            let text = brief(text, TEXT);
            let row = format!("The text \"{text}\": is it a size? It was not read as one");
            self.add(LEFT, "unread", &row, "The part may need it.");
        }
        for text in thick.iter().filter(|t| !unread.contains(t)) {
            let text = brief(text, TEXT);
            let row = format!("The text \"{text}\": does it say how thick the part is?");
            self.add(LEFT, "unread", &row, "If it does, type that number.");
        }
        // These can be the reason. The others are about a part that is there.
        self.aside(|topic| {
            use Topic::{
                Comments, Crowded, Hidden, NoNumber, Pictorial, Pictures, Scales, Tables, Unread,
                Unseen,
            };
            matches!(
                topic,
                Crowded
                    | NoNumber
                    | Unread
                    | Unseen
                    | Hidden
                    | Comments
                    | Scales
                    | Pictures
                    | Pictorial
                    | Tables
            )
        });
        self.summary = if of_a_file {
            kept.line(next)
        } else {
            format!(
                "{}{}{line} Next: {}",
                self.page,
                kept.how(),
                kept.next(next)
            )
        };
    }
}
