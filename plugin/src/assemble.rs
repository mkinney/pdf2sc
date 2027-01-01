//! Builds the part in the open design: the parameters, then the steps of the plan, then the look at what came
//! out. When anything is not as planned, the run fails, and SolidCraft takes all of it back.
//! Provenance: original code against SolidCraft's commands (docs/commands, v0.68.0).

use crate::build::flat;
use crate::build::look;
use crate::build::look_ask::{Place, questions};
use crate::build::look_chain::strays;
use crate::build::look_hidden::left_off;
use crate::build::num::named;
use crate::build::own::{asked, is_saved, unit_of};
use crate::build::plan::Plan;
use crate::build::rounded::{on_the_part, rounded};
use crate::build::sheet::Sheet;
use crate::build::steps::{Made, filled};
use crate::build::tolerances::TOLERANCE;
use crate::component::{apply, bodies, measures, opened, read_design, run, say, show};
use crate::file::Unit;
use crate::panel;
use crate::part::{self, Part};
use crate::{older, short, table};
use craft::plugin::types::PluginError;
use serde_json::{Value, json};

use crate::component::craft;

type Done<T> = Result<T, PluginError>;

/// What ends a run whose steps have begun.
fn failed(why: &str) -> PluginError {
    PluginError::Unsupported(format!(
        "Nothing was built, and the design is as it was: {why}."
    ))
}

/// The active component, or why the part cannot be built in it.
fn place() -> Done<Result<Place, String>> {
    let reply = run("component.list", &json!({"compact": true, "bodies": true}))?;
    let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    let path = list(reply.get("active_path"));
    let all = list(reply.get("components"));
    let active = reply.get("active");
    let children = all.iter().flat_map(|c| list(c.get("children")));
    let on_the_way = |c: &Value| c.get("id").is_some_and(|id| path.contains(id));
    // The views are taken from the top of the design: a component that is turned there would show other sides.
    let turned = |c: &Value| {
        let row = |i: usize| list(c.get("transform").and_then(|t| t.get(i)));
        let entry = |i: usize, k: usize| row(i).get(k).and_then(Value::as_f64);
        let one = |i: usize| entry(i, i).is_some_and(|v| (v - 1.0).abs() > 1e-9);
        (0..3).any(one)
    };
    let mine = all.iter().find(|c| c.get("id") == active);
    let Some(mine) = mine else {
        return Err(failed("SolidCraft does not say which component is active"));
    };
    if children.filter(on_the_way).any(|c| turned(&c)) {
        return Ok(Err("The active component is turned in the design, and the plugin cannot compare its views with the drawing. Make the whole design active, and press Build the part again.".into()));
    }
    let bodies = list(mine.get("bodies"));
    let name = |b: &Value| b.as_str().map(String::from);
    let id = |c: &Value| c.as_u64().or_else(|| c.get("id").and_then(Value::as_u64));
    Ok(Ok(Place {
        path: path.iter().filter_map(Value::as_u64).collect(),
        bodies: bodies.iter().filter_map(name).collect(),
        children: list(mine.get("children")).iter().filter_map(id).collect(),
    }))
}

/// Runs one step. SolidCraft names the features that it could not build in the reply.
fn step(command: &str, args: &Value) -> Done<Value> {
    let reply = run(command, args)?;
    let errors = reply.get("errors").and_then(Value::as_array);
    match errors.and_then(|e| e.first()) {
        None => Ok(reply),
        Some(e) => Err(failed(&format!(
            "SolidCraft refused a step ({})",
            short(&e.to_string(), 160)
        ))),
    }
}

/// The one body that was built, as SolidCraft measures it.
fn measured(body: &str) -> Done<Value> {
    let reply = run("inspect.measure", &json!({"bodies": [body]}))?;
    let all = reply.get("bodies").and_then(Value::as_array);
    match all.map(Vec::as_slice) {
        Some([one]) => Ok(one.clone()),
        _ => Err(failed("the part would not be one body")),
    }
}

/// What the views of the sheet show of the built part. For the view that is a section, the half towards the
/// eye is cut away, looked at, and the cut is deleted again.
fn pictures(sheet: &Sheet, body: &str, whole: &Value, place: &Place) -> Done<Vec<Value>> {
    const LOOK: &str = "drawing.view.snapshot";
    let asked = questions(sheet, place);
    let mut out = Vec::new();
    for (i, question) in asked.iter().enumerate() {
        let Some(section) = sheet.section.filter(|s| s.view == i) else {
            out.push(run(LOOK, question)?);
            continue;
        };
        let ends = ["min", "max"].map(|k| whole.get("bbox").and_then(|b| b.get(k)));
        let all = ends.into_iter().flatten().filter_map(Value::as_array);
        let far = all.flatten().filter_map(Value::as_f64);
        let far = far.fold(0.0, |a: f64, b| a.max(b.abs())) + 10.0;
        let mut corner = [-far; 3];
        corner[section.axis.min(2)] = section.at - if section.sign > 0.0 { 0.0 } else { 2.0 * far };
        let cut = step(
            "solid.box",
            &json!({"corner": corner, "length": 2.0 * far, "width": 2.0 * far, "height": 2.0 * far,
                    "operation": "cut", "targets": [body], "name": "Section, only for a look"}),
        )?;
        out.push(run(LOOK, question)?);
        let feature = cut.get("feature").cloned().unwrap_or(Value::Null);
        step("timeline.delete", &json!({"feature": feature}))?;
        if measured(body)?.get("volume_mm3") != whole.get("volume_mm3") {
            return Err(failed("the section for the look could not be taken back"));
        }
    }
    Ok(out)
}

/// Gives the last dimension its tolerance. False when SolidCraft saved another one: that is taken back, it stands in
/// the comment of the parameter only, and the result says so. What SolidCraft refuses ends the whole run, whatever a
/// plugin does then: so only what it is known to take gets here. `per`: how many mm the unit of the design is, as far
/// as it is known.
fn tolerate(args: &Value, per: &mut f64) -> Done<bool> {
    let meant = &args["tolerance"];
    let mut call = json!({"dimension": args["dimension"]});
    let role = args.get("role");
    if let Some(role) = role {
        call["role"] = role.clone();
        return Ok(run(TOLERANCE, &call)?.get("role") == Some(role));
    }
    for _ in 0..2 {
        call["tolerance"] = asked(meant, *per);
        let reply = run(TOLERANCE, &call)?;
        let saved = reply.get("tolerance").unwrap_or(&Value::Null);
        if is_saved(meant, saved) {
            return Ok(true);
        }
        match unit_of(&call["tolerance"], saved) {
            Some(unit) => *per = unit,
            None => break,
        }
    }
    call["tolerance"] = Value::Null;
    let reply = run(TOLERANCE, &call)?;
    match reply.get("tolerance") {
        Some(Value::Null) => Ok(false),
        _ => Err(failed("a wrong tolerance could not be taken back")),
    }
}

/// Gives the sizes whose tolerance SolidCraft did not save as it was meant.
fn assemble(plan: &Plan, names: &[Option<String>], body: &str) -> Done<Vec<usize>> {
    let mut made = Made::default();
    made.body = body.into();
    let (mut per, mut refused) = (1.0, Vec::new());
    for (command, args) in &plan.steps {
        let lacks = |i: &usize| names.get(*i).is_none_or(Option::is_none);
        if Plan::needs(args).iter().any(lacks) {
            return Err(failed("a parameter that the part needs is not there"));
        }
        let name = |i: usize| names.get(i).cloned().flatten().unwrap_or_default();
        let args = filled(args, &name, &made);
        if command == TOLERANCE {
            if !tolerate(&args, &mut per)? {
                refused.extend(args["size"].as_u64().map(|i| i as usize));
            }
            continue;
        }
        made.take(command, &step(command, &args)?);
    }
    Ok(refused)
}

/// The entry `build`.
pub fn build() -> Done<Value> {
    let (mut kept, design) = match opened()? {
        Ok(both) => both,
        Err(why) => return say(why),
    };
    let rows = table::rows(&kept, &design);
    let plan = match &kept.part {
        Part::Can(plan) => plan,
        Part::Cannot(_) => return say(&part::lines(&kept, &rows).join(" ")),
    };
    let before = bodies()?;
    if let Some(built) = kept.built.as_ref().filter(|b| before.contains(b)) {
        return say(&format!(
            "The part is built already: \"{built}\". To build it once more, delete that one, or open the file again."
        ));
    }
    if let Err(why) = part::ready(plan, &rows) {
        return say(&why);
    }
    let ticked = kept.sizes.iter().filter(|s| s.ticked).count();
    if let Err(why) = part::room(plan, ticked) {
        return say(&why);
    }
    let place = match place()? {
        Ok(place) => place,
        Err(why) => return say(&why),
    };
    let body = part::body_name(&kept, &before);
    let calls = if ticked == 0 {
        Vec::new()
    } else {
        match table::calls(&mut kept, &design) {
            Ok(calls) => calls,
            Err(why) => {
                show(&kept, &table::rows(&kept, &design), &design, &why)?;
                return Ok(json!({"done": false, "status": why}));
            }
        }
    };
    // What to say about the parts from before: those that share a size, and those that a new value changes.
    let sharing = if older::changes(&calls) {
        String::new()
    } else {
        older::sharing(&kept, &rows, &design, &before)
    };
    let was = measures(&calls, &before)?;
    let broken = apply(&calls)?;
    let changed = older::after(&calls, &design, &before, &was, &measures(&calls, &before)?);
    let design = read_design()?;
    let Part::Can(plan) = &kept.part else {
        return say("Open the file again.");
    };
    let names = part::parameters(&kept, &design);
    let refused = assemble(plan, &names, &body)?;
    let after = bodies()?;
    if after.len() != before.len() + 1 || !before.iter().all(|b| after.contains(b)) {
        return Err(failed("the part would not be one body of its own"));
    }
    let whole = measured(&body)?;
    let sheet = part::sheet(&kept, plan, &design);
    let shots = pictures(&sheet, &body, &whole, &place)?;
    let looks = flat::thick(&sheet, &whole).and_then(|()| look::unlike(&sheet, &shots));
    looks.map_err(|why| {
        let name = |i: usize| names.get(i).cloned().flatten().unwrap_or_default();
        failed(&format!(
            "what these sizes make does not look like the drawing. {}",
            named(&why, name)
        ))
    })?;
    table::finish(&mut kept, &design);
    let rows = table::rows(&kept, &design);
    let mut let_pass = String::new();
    for (i, mm) in rounded(&sheet, &shots) {
        if let (Some(row), Some(size)) = (rows.get(i), kept.sizes.get(i)) {
            let its = on_the_part(mm, size.unit.unwrap_or(Unit::Mm));
            let_pass += &format!(" Check {}: the number can be rounded, {its}.", row.size);
        }
    }
    for view in left_off(&sheet, &shots) {
        let_pass += &format!(" Assumed: {view}.");
    }
    for stray in strays(&sheet, &shots, (1.0, "mm")) {
        let at = stray.sizes.iter().filter_map(|i| rows.get(*i));
        let at: Vec<String> = at.map(|row| row.size.clone()).collect();
        let_pass += &match at.as_slice() {
            [] => format!(" Not in the part: {}.", stray.text),
            all => format!(
                " Check {}: {}. Is a hole missing?",
                all.join(", "),
                stray.text
            ),
        };
    }
    if let Part::Can(plan) = &mut kept.part {
        plan.tolerated.retain(|i| !refused.contains(i));
    }
    let Part::Can(plan) = &kept.part else {
        return say("Open the file again.");
    };
    let status = part::result(&kept, plan, &rows, &body, &whole, calls.len())
        .ok_or_else(|| failed("the part has no volume"))?;
    kept.built = Some(body);
    let rows = table::rows(&kept, &design);
    let status = status + &let_pass + &changed + &sharing + &panel::broken(&broken);
    show(&kept, &rows, &design, &status)
}
