// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Turns `sources.json`, `units/` and `syllabuses/` into Rust statics in
//! `$OUT_DIR/packaged.rs`, which `src/lib.rs` includes. So the files are parsed
//! here, when the crate is built, and never when it runs.
//!
//! The fields' types are the schemas'; serde refuses a field that is not one
//! of them. Here too is what the schemas cannot say: that each file sits under
//! the source it cites, that references follow the MOS's numbering, that ids
//! are not repeated within a compilation, and that each criterion a lesson
//! plans is in the units its syllabus names, by id and reference, with no
//! sub-items of its own. Files that break any of it do not build.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs, process};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sources {
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    id: String,
    kind: SourceKind,
    title: String,
    reference: String,
    register_id: Option<String>,
    version: String,
    date: String,
    url: String,
    files: Vec<SourceFile>,
    read: String,
    licence: String,
    attribution: String,
    changes: String,
}

#[derive(Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
enum SourceKind {
    MosCompilation,
    SampleSyllabus,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceFile {
    name: String,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Unit {
    source: String,
    id: String,
    reference: String,
    title: String,
    description: String,
    elements: Vec<Element>,
    range_of_variables: Vec<Item>,
    underpinning_knowledge: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Element {
    id: String,
    reference: String,
    title: String,
    #[serde(default)]
    lead_in: Vec<String>,
    criteria: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    id: String,
    reference: String,
    text: String,
    #[serde(default)]
    items: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Syllabus {
    source: String,
    units_source: String,
    title: String,
    description: String,
    scale: Scale,
    lessons: Vec<Lesson>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scale {
    id: String,
    heading: String,
    levels: Vec<Level>,
    final_standard: String,
    #[serde(default)]
    notes: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Level {
    level: String,
    words: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lesson {
    number: u32,
    title: String,
    phase: u32,
    dual_hours: f64,
    solo_hours: f64,
    instrument_hours: f64,
    planned: Vec<Planned>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Planned {
    criterion: String,
    reference: String,
    standard: Option<String>,
    solo: Option<bool>,
}

fn main() {
    for path in ["sources.json", "units", "syllabuses", "build.rs"] {
        println!("cargo::rerun-if-changed={path}");
    }
    let sources: Sources = read("sources.json");
    let mut errors = Vec::new();
    check_sources(&sources.sources, &mut errors);
    let kinds: BTreeMap<&str, SourceKind> = sources
        .sources
        .iter()
        .map(|s| (s.id.as_str(), s.kind))
        .collect();

    let mut compilations: BTreeMap<String, Vec<Unit>> = BTreeMap::new();
    for (dir, file) in json_files("units", true) {
        let unit: Unit = read(&format!("units/{dir}/{file}"));
        let at = format!("units/{dir}/{file}");
        if kinds.get(dir.as_str()) != Some(&SourceKind::MosCompilation) {
            errors.push(format!(
                "{at}: {dir:?} is not a MOS compilation in sources.json"
            ));
        }
        if unit.source != dir {
            errors.push(format!(
                "{at}: its source is {:?}, not its directory's",
                unit.source
            ));
        }
        if format!("{}.json", unit.reference) != file {
            errors.push(format!(
                "{at}: the file is not named for its unit, {}",
                unit.reference
            ));
        }
        check_unit(&unit, &at, &mut errors);
        compilations.entry(dir).or_default().push(unit);
    }
    for (dir, units) in &compilations {
        let mut seen = BTreeSet::new();
        for unit in units {
            for (id, reference) in unit_ids(unit) {
                if !seen.insert(id) {
                    errors.push(format!("units/{dir}: id {id} ({reference}) is repeated"));
                }
            }
        }
    }

    let mut syllabuses = Vec::new();
    for (_, file) in json_files("syllabuses", false) {
        let syllabus: Syllabus = read(&format!("syllabuses/{file}"));
        let at = format!("syllabuses/{file}");
        if format!("{}.json", syllabus.source) != file {
            errors.push(format!(
                "{at}: the file is not named for its source, {}",
                syllabus.source
            ));
        }
        if kinds.get(syllabus.source.as_str()) != Some(&SourceKind::SampleSyllabus) {
            errors.push(format!(
                "{at}: {:?} is not a sample syllabus in sources.json",
                syllabus.source
            ));
        }
        match compilations.get(&syllabus.units_source) {
            Some(units) => check_syllabus(&syllabus, units, &at, &mut errors),
            None => errors.push(format!(
                "{at}: its units_source {:?} has no units",
                syllabus.units_source
            )),
        }
        syllabuses.push(syllabus);
    }

    if !errors.is_empty() {
        fail(&errors.join("\n"));
    }
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("packaged.rs");
    let code = generate(&sources.sources, &compilations, &syllabuses);
    fs::write(out, code).unwrap_or_else(|e| fail(&e.to_string()));
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}

fn read<T: for<'de> Deserialize<'de>>(path: &str) -> T {
    let text = fs::read_to_string(path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
    serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{path}: {e}")))
}

/// The JSON files under `root` (one level of directories below it when
/// `nested`), as (directory, file name), in byte order.
fn json_files(root: &str, nested: bool) -> Vec<(String, String)> {
    let names = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap_or_else(|e| fail(&format!("{}: {e}", dir.display())))
            .map(|entry| {
                entry
                    .expect("a directory entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    };
    let mut files = Vec::new();
    if nested {
        for dir in names(Path::new(root)) {
            for file in names(&Path::new(root).join(&dir)) {
                files.push((dir.clone(), file));
            }
        }
    } else {
        for file in names(Path::new(root)) {
            files.push((String::new(), file));
        }
    }
    files
}

fn check_sources(sources: &[Source], errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for source in sources {
        if !seen.insert(&source.id) {
            errors.push(format!("sources.json: {} is listed twice", source.id));
        }
        let is_mos = source.kind == SourceKind::MosCompilation;
        if is_mos != source.register_id.is_some() {
            errors.push(format!(
                "sources.json: {}: a register_id is given for a MOS compilation, and only for one",
                source.id
            ));
        }
    }
}

/// The letters the MOS numbers items with at each depth: (a), (i), (A).
fn marker(depth: usize, index: usize) -> String {
    const ROMAN: [&str; 20] = [
        "i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv",
        "xv", "xvi", "xvii", "xviii", "xix", "xx",
    ];
    let letter = |base: u8, i: usize| {
        let mut s = String::new();
        if i >= 26 {
            s.push(char::from(base + (i / 26 - 1) as u8));
        }
        s.push(char::from(base + (i % 26) as u8));
        s
    };
    match depth {
        0 => letter(b'a', index),
        1 => ROMAN
            .get(index)
            .map_or_else(|| format!("?{index}"), |r| r.to_string()),
        _ => letter(b'A', index),
    }
}

fn check_unit(unit: &Unit, at: &str, errors: &mut Vec<String>) {
    for (n, element) in unit.elements.iter().enumerate() {
        let expected = format!("{}.{}", unit.reference, n + 1);
        if element.reference != expected {
            errors.push(format!(
                "{at}: element {} should be {expected}",
                element.reference
            ));
        }
        check_items(&element.criteria, &element.reference, 0, at, errors);
    }
    check_items(
        &unit.range_of_variables,
        &format!("{} 3", unit.reference),
        0,
        at,
        errors,
    );
    check_items(
        &unit.underpinning_knowledge,
        &format!("{} 4", unit.reference),
        0,
        at,
        errors,
    );
}

fn check_items(items: &[Item], parent: &str, depth: usize, at: &str, errors: &mut Vec<String>) {
    for (i, item) in items.iter().enumerate() {
        let expected = format!("{parent}({})", marker(depth, i));
        if item.reference != expected {
            errors.push(format!(
                "{at}: item {} should be {expected}",
                item.reference
            ));
        }
        check_items(&item.items, &item.reference, depth + 1, at, errors);
    }
}

/// Every id in a unit, with its reference.
fn unit_ids(unit: &Unit) -> Vec<(&str, &str)> {
    fn items<'a>(list: &'a [Item], out: &mut Vec<(&'a str, &'a str)>) {
        for item in list {
            out.push((&item.id, &item.reference));
            items(&item.items, out);
        }
    }
    let mut out = vec![(unit.id.as_str(), unit.reference.as_str())];
    for element in &unit.elements {
        out.push((&element.id, &element.reference));
        items(&element.criteria, &mut out);
    }
    items(&unit.range_of_variables, &mut out);
    items(&unit.underpinning_knowledge, &mut out);
    out
}

fn check_syllabus(syllabus: &Syllabus, units: &[Unit], at: &str, errors: &mut Vec<String>) {
    // Each criterion or sub-item a lesson can plan: id -> (reference, has sub-items).
    fn gradable<'a>(list: &'a [Item], out: &mut BTreeMap<&'a str, (&'a str, bool)>) {
        for item in list {
            out.insert(&item.id, (&item.reference, !item.items.is_empty()));
            gradable(&item.items, out);
        }
    }
    let mut criteria = BTreeMap::new();
    for element in units.iter().flat_map(|u| &u.elements) {
        gradable(&element.criteria, &mut criteria);
    }
    let levels: Vec<&str> = syllabus
        .scale
        .levels
        .iter()
        .map(|l| l.level.as_str())
        .collect();
    if !levels.contains(&syllabus.scale.final_standard.as_str()) {
        errors.push(format!(
            "{at}: the final standard is not one of the scale's levels"
        ));
    }
    for (n, lesson) in syllabus.lessons.iter().enumerate() {
        if lesson.number as usize != n + 1 {
            errors.push(format!("{at}: lesson {} is out of order", lesson.number));
        }
        let mut seen = BTreeSet::new();
        for planned in &lesson.planned {
            let here = format!("{at}: lesson {}, {}", lesson.number, planned.reference);
            if !seen.insert(&planned.criterion) {
                errors.push(format!("{here}: planned twice"));
            }
            match criteria.get(planned.criterion.as_str()) {
                None => errors.push(format!(
                    "{here}: no criterion has the id {}",
                    planned.criterion
                )),
                Some((reference, _)) if *reference != planned.reference => errors.push(format!(
                    "{here}: the id {} is {reference}'s",
                    planned.criterion
                )),
                Some((_, true)) => errors.push(format!(
                    "{here}: it has sub-items, which are planned in its place"
                )),
                Some(_) => {}
            }
            match (&planned.standard, planned.solo) {
                (Some(standard), None) if levels.contains(&standard.as_str()) => {}
                (None, Some(true)) => {}
                _ => errors.push(format!(
                    "{here}: give either a standard among the scale's levels, or solo: true"
                )),
            }
        }
    }
}

fn generate(
    sources: &[Source],
    compilations: &BTreeMap<String, Vec<Unit>>,
    syllabuses: &[Syllabus],
) -> String {
    let mut out =
        String::from("// Generated by build.rs from sources.json, units/ and syllabuses/.\n");
    writeln!(out, "static SOURCES: [Source; {}] = [", sources.len()).unwrap();
    for s in sources {
        let files: Vec<String> = s
            .files
            .iter()
            .map(|f| {
                format!(
                    "SourceFile {{ name: {:?}, sha256: {:?} }}",
                    f.name, f.sha256
                )
            })
            .collect();
        writeln!(
            out,
            "    Source {{ id: {:?}, kind: SourceKind::{}, title: {:?}, reference: {:?}, \
             register_id: {:?}, version: {:?}, date: {:?}, url: {:?}, files: &[{}], read: {:?}, \
             licence: {:?}, attribution: {:?}, changes: {:?} }},",
            s.id,
            match s.kind {
                SourceKind::MosCompilation => "MosCompilation",
                SourceKind::SampleSyllabus => "SampleSyllabus",
            },
            s.title,
            s.reference,
            s.register_id,
            s.version,
            s.date,
            s.url,
            files.join(", "),
            s.read,
            s.licence,
            s.attribution,
            s.changes,
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();

    writeln!(
        out,
        "static COMPILATIONS: [(&str, &[Unit]); {}] = [",
        compilations.len()
    )
    .unwrap();
    for (source, units) in compilations {
        writeln!(out, "    ({source:?}, &[").unwrap();
        for u in units {
            let elements: Vec<String> = u
                .elements
                .iter()
                .map(|e| {
                    format!(
                        "Element {{ id: {:?}, reference: {:?}, title: {:?}, lead_in: &{:?}, criteria: {} }}",
                        e.id,
                        e.reference,
                        e.title,
                        e.lead_in,
                        items(&e.criteria)
                    )
                })
                .collect();
            writeln!(
                out,
                "        Unit {{ id: {:?}, reference: {:?}, title: {:?}, description: {:?}, \
                 elements: &[{}], range_of_variables: {}, underpinning_knowledge: {} }},",
                u.id,
                u.reference,
                u.title,
                u.description,
                elements.join(", "),
                items(&u.range_of_variables),
                items(&u.underpinning_knowledge),
            )
            .unwrap();
        }
        writeln!(out, "    ]),").unwrap();
    }
    writeln!(out, "];").unwrap();

    writeln!(
        out,
        "static SYLLABUSES: [Syllabus; {}] = [",
        syllabuses.len()
    )
    .unwrap();
    for s in syllabuses {
        let levels: Vec<String> = s
            .scale
            .levels
            .iter()
            .map(|l| format!("Level {{ level: {:?}, words: {:?} }}", l.level, l.words))
            .collect();
        let lessons: Vec<String> = s
            .lessons
            .iter()
            .map(|l| {
                let planned: Vec<String> = l
                    .planned
                    .iter()
                    .map(|p| {
                        let mark = match &p.standard {
                            Some(standard) => format!("Mark::Standard({standard:?})"),
                            None => "Mark::Solo".to_string(),
                        };
                        format!(
                            "Planned {{ criterion: {:?}, reference: {:?}, mark: {mark} }}",
                            p.criterion, p.reference
                        )
                    })
                    .collect();
                format!(
                    "Lesson {{ number: {}, title: {:?}, phase: {}, dual_hours: {:?}, solo_hours: {:?}, \
                     instrument_hours: {:?}, planned: &[{}] }}",
                    l.number,
                    l.title,
                    l.phase,
                    l.dual_hours,
                    l.solo_hours,
                    l.instrument_hours,
                    planned.join(", ")
                )
            })
            .collect();
        writeln!(
            out,
            "    Syllabus {{ source: {:?}, units_source: {:?}, title: {:?}, description: {:?}, \
             scale: Scale {{ id: {:?}, heading: {:?}, levels: &[{}], final_standard: {:?}, notes: &{:?} }}, \
             lessons: &[{}] }},",
            s.source,
            s.units_source,
            s.title,
            s.description,
            s.scale.id,
            s.scale.heading,
            levels.join(", "),
            s.scale.final_standard,
            s.scale.notes,
            lessons.join(", "),
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();
    out
}

fn items(list: &[Item]) -> String {
    let items: Vec<String> = list
        .iter()
        .map(|i| {
            format!(
                "Item {{ id: {:?}, reference: {:?}, text: {:?}, items: {} }}",
                i.id,
                i.reference,
                i.text,
                items(&i.items)
            )
        })
        .collect();
    format!("&[{}]", items.join(", "))
}
