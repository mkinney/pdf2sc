//! Why a part is not built, in words, and what the person can do about it.
//! Provenance: original code.

use super::Stop;
use super::apart::NEARLY;
use super::bent::OTHER_ROUND;
use super::chamfers::{LONG_OR_MANY, OTHER_COUNT};
use super::cut::NOT_ONE;
use super::diameters::TOO_CLOSE;
use super::floors::{DEEPER, TOO_DEEP};
use super::follows::{COUNT, EITHER as EITHER_PLACES, MIDDLE, WHICH};
use super::look_thread::EITHER;
use super::lost::{ONE_PLACE, TOO_SMALL};
use super::no_round::{NO_ARC, NO_ROUND};
use super::num::named;
use super::page::TOO_MANY;
use super::round_sizes::{ONE_OF_MORE, ONLY_DASHED};
use super::thread_groups::PIECES;
use super::thread_note::UNCLEAR;
use super::threads::{COUNTS, NOT_LISTED, RANGE, WORD};
use super::unplaced::WHICH_ROUND;
use super::unseen::NO_STEP;
use super::views::{EITHER as EITHER_VIEW, NO_LINE_UP, NO_PROJECTION, NOT_THERE, SMALL_SHAPE};
use super::walls::NO_DEPTH_AT_ALL;

/// What the person can do about it, by the rule.
pub fn advice(rule: &str) -> &'static str {
    match rule {
        "no lines of the drawing in the file" => {
            "Open your work on the web page again, let it write the lines of the drawing into the file (step 3), and save it. A scan or a photo has no such lines."
        }
        NO_PROJECTION => {
            "Say on the web page, in step 1, where the view from above stands. The other way round it is another part."
        }
        "a size that nobody has confirmed" => "Confirm it on the web page, or delete it there.",
        "a size without a number" => "Add the number on the web page.",
        "a size without a place on the drawing" => {
            "The builder cannot know where it belongs. Mark it on the drawing, on the web page."
        }
        DEEPER => "Compare both numbers with the drawing: one of them is wrong.",
        TOO_DEEP => {
            "Compare both numbers with the drawing: one of them is wrong. The thickness can also be that of another drawing."
        }
        "only one view" => {
            "How thick is it? Drop the drawing on the web page again and type it there. A turned part needs no thickness."
        }
        NO_LINE_UP | "two views on the same side" => {
            "Which views belong to the part? Open the file again and type their numbers into \"Which views\", such as 1, 3. The builder takes one part at a time, without pictures and without details in another scale."
        }
        "a side that no view shows" => {
            "What does it look like from there? The views show only straight sides, and a bar with three corners or with a round side looks the same in them as a square one. The builder needs a drawing with this view."
        }
        SMALL_SHAPE => {
            "Is it a view of the part, or a mark of the sheet? A view has to stand in line with another one. When it is only a mark, open the file again and type the numbers of the other views into \"Which views\"."
        }
        TOO_SMALL => {
            "On the paper it is as short as a line is wide, so no size can stand at it, and without it the part would be fuller than it is drawn. The builder needs a drawing that shows this place larger. Or draw the part with the sizes as parameters."
        }
        ONE_PLACE => {
            "On the paper they are hardly further apart than a line is wide, and the builder would make them one. It needs a drawing that shows this place larger, or that has them level when they are. Or draw the part with the sizes as parameters."
        }
        NOT_THERE => "Open the file again and type only numbers of this list into \"Which views\".",
        EITHER_VIEW => {
            "It stands about as near to the one as to the other, and the builder does not guess. Mark it on the web page closer to its own view, or delete it there when it is not for this part."
        }
        "a shape as wide as the page" => {
            "Is it a view of the part, or does it belong to the sheet? The builder cannot tell."
        }
        "a view in another kind of line" => {
            "It stands in line with a view, but its lines are not of the kind that the sizes point at. The builder takes the lines of one kind for the edges of the part."
        }
        "more lines close to each other than the builder can look through" => {
            "Between them could be a view of the part. A large table or a picture made of lines can be the reason."
        }
        TOO_MANY => {
            "The builder takes no such sheet for a simple part. It needs a PDF without what the reason names, if that is no part of the shape. Or draw the part with the sizes as parameters."
        }
        "lines inside a view that form no closed window" | "something inside of a window" => {
            "Are they letters or a picture, drawn as lines? The builder leaves out only a word that stands clear of the edges. It needs a PDF without them. Or draw the part with the sizes as parameters."
        }
        "a view that touches the frame of the sheet" => {
            "What touches the frame is taken for a part of the sheet, and this stands in line with a view."
        }
        "a dashed line that goes on beyond its view" => {
            "A hidden edge ends inside of its view. The builder does not know what this line is."
        }
        "a middle line where no round is" => {
            "A hole or a round may belong to it that the builder does not see."
        }
        "a size that no place of the part goes by" => {
            "It says how far two places are apart, and no other size ties them to the rest of the part. Is a size missing? If it is only for reference, say so on the web page."
        }
        "a depth that no hole of the part has" => {
            "The builder takes a depth only for a round hole that a view shows as a circle, and for a bore that ends so deep. Look on the web page at what the depth belongs to."
        }
        "a diameter off the middle of a turned part" => {
            "The part looks like a turned one, and this round is not around its middle: a hole across it is more than the builder knows."
        }
        "THRU at a turned part without a bore from end to end" => {
            "The drawing shows no bore that goes through. Look at the size and at the word beside it on the web page."
        }
        NOT_LISTED => {
            "The drawing does not say the drill, and the builder has none for this thread. Write it into the note on the web page, such as #4-40 THRU, .089 DRILL; a metric thread with its pitch, such as M6x1, and one over an inch as 1.25-7."
        }
        RANGE => {
            "Look at the note on the drawing again, and correct the thread or the drill on the web page."
        }
        COUNTS => {
            "How many holes have it? Correct the note, or how many times it is there, on the web page."
        }
        UNCLEAR => {
            "Write the note on the web page with one depth for the thread and one for the drill, in the unit of the drawing, such as #4-40 .50 DEEP, DRILL .62 DEEP. When the hole goes through, write DRILL THRU."
        }
        WORD => {
            "Take the word out of the note on the web page when it changes nothing about the shape."
        }
        "a thread that fits no group of equal holes" => {
            "How many holes have it? Write it into the note on the web page, such as 4X, or mark one of the holes there as a diameter, with its drill."
        }
        "a hole that is seen only from the side" => {
            "No view shows its circle, and the dashed lines in the views do not give one clear through hole. Add a view that shows it as a circle, or mark it clearly in two views."
        }
        PIECES => {
            "The file has this hole with a gap or as pieces that do not meet, and the builder takes only a whole circle for a hole. A size on the web page does not help here: it needs a PDF that has the circle whole. Or draw the part with the sizes as parameters."
        }
        COUNT => {
            "Which places have it? Correct how many times it is there, or mark the size at each of them on the web page."
        }
        EITHER_PLACES | WHICH => {
            "Which places have it? Mark the size at each of them on the web page."
        }
        MIDDLE => {
            "The builder takes only the middle of the whole view, when the two sides lie evenly about it; on a flat part also a hole there, when the length goes to it from an edge. Look at the word on the drawing. When another middle is meant, take the word out of what stands beside the size on the web page, and mark there how far one side is from an edge."
        }
        EITHER => {
            "Which hole has this thread? Mark the one without a size as a diameter on the web page: with the drill when it has the thread, else with its own size."
        }
        WHICH_ROUND => {
            "Which ones are meant? Mark one of them as a diameter or a radius on the web page."
        }
        NOT_ONE => {
            "The builder takes a section along one plane, straight through the holes that it shows."
        }
        OTHER_ROUND => {
            "It is drawn around the middle of the round inside of it, so the wall and that round give its radius. Look at these sizes on the drawing again, or mark the outer round with its own size on the web page."
        }
        ONLY_DASHED => {
            "It lies on the far side of its view: a boss there, or a hole that begins there. Another view has to show which of the two it is, and how high or how deep. If the drawing has no such view, draw the part with the sizes as parameters."
        }
        NO_ARC => {
            "The lines there are straight strokes: too few to tell a round from corners, or not on one circle. If it is a round, use a PDF that has it as an arc, or draw the part with the sizes as parameters. If not, mark the size at its own round on the web page."
        }
        NO_ROUND => {
            "The builder takes rounds only from the outlines of the views. Mark three points of its round on the web page, or delete the size there when it is not for this part."
        }
        "a counterbore without the hole in it" => "Mark the smaller hole on the web page too.",
        TOO_CLOSE => {
            "Both are drawn equally large, and their extension lines do not say which one is where. Look at the two numbers on the drawing again. When both are right, draw the part with the sizes as parameters."
        }
        LONG_OR_MANY => {
            "Is the number the length of the chamfer, or how many there are? Write the note on the web page so that it can mean only one: 2 X 45° for a length of 2, or 2X 1 X 45° for two edges with a length of 1."
        }
        OTHER_COUNT => {
            "Which edges have it? Correct on the web page how many times it is there, or write TYP into the note when it counts for all that are drawn this large."
        }
        ONE_OF_MORE => {
            "Do all of them have this size? If so, write on the web page how many times it is there. If not, mark the size of each one."
        }
        "a corner without a size" | "a hole without a place" => {
            "Open the drawing on the web page again: the page asks for what is missing."
        }
        "a size that ends at no edge" => {
            "The builder cannot know what it measures. Open the drawing on the web page again."
        }
        "a hole without a size of its own" | "a size for another number of holes" => {
            "Which holes have which size? Open the drawing on the web page again: it asks for each hole."
        }
        "a hole that does not go through a flat part" => {
            "One view does not show the bottom of a hole. Build the part without it, and cut the hole yourself."
        }
        NO_STEP => {
            "The drawing shows a step in this hole. How deep is its wide end? Mark a note about its depth on the web page, such as 6 DEEP."
        }
        NO_DEPTH_AT_ALL => {
            "Does it go through, or how deep is it? Say it on the web page: type THRU as what stands beside its number, or behind the thread in its note, or mark a note about its depth."
        }
        "a word beside a hole that the builder does not know" => {
            "It knows only THRU and one fit for a hole there, such as H7. When the word changes nothing about the shape, take it out of what stands beside the number on the web page, and keep it as a note."
        }
        "a depth that is no plain number" => {
            "Write the note on the web page with one number and DEEP, such as 9 DEEP or 1.25 DEEP."
        }
        "a drawing without a unit" => {
            "Say on the web page, in step 1, whether it is in millimeters or inches."
        }
        "a depth that belongs to no hole" => {
            "Open the note on the web page and say which hole is so deep."
        }
        "a drawing that does not lie straight" => "Turn it by whole quarters on the web page.",
        rule if rule.contains("without a size") => {
            "Mark this size on the web page. When it is not on the drawing, somebody has to say it."
        }
        NEARLY => {
            "So little can come from rounded numbers or from a tolerance: none of them has to be wrong. The part needs one number for each place."
        }
        rule if rule.contains("add up") => "Look at these numbers on the drawing again.",
        _ => "",
    }
}

/// The reason in words. `name`: how a size is called.
pub fn why(stop: &Stop, name: &dyn Fn(usize) -> String) -> String {
    let about = if stop.about.is_empty() {
        String::new()
    } else {
        format!(" ({})", named(&stop.about, name))
    };
    format!(
        "The part cannot be built: {}{about}. {}",
        stop.rule,
        advice(&stop.rule)
    )
    .trim_end()
    .into()
}
