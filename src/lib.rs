// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! CASA's competency standards, read into JSON and built into Rust statics:
//! the units of competency of Part 61 MOS Schedule 2, and the planning
//! matrices of CASA's sample syllabuses.
//!
//! Every source version is kept beside the others, and everything is found
//! through the source it was read from (its id in `sources.json`), so a
//! training record that cites a version is read through that version. Each
//! item of a unit has a stable [`Item::id`], kept when a later compilation
//! renumbers it; its [`Item::reference`] (`A3.2(d)`) is the label the MOS
//! gives it in that compilation.
//!
//! ```
//! use au_casa_competency_standards::{criterion, syllabus, Mark};
//!
//! let rpl = syllabus("rpl-a-part-141-v2.1").expect("packaged");
//! assert_eq!(rpl.scale.final_standard, "1");
//!
//! let first_solo = &rpl.lessons[10];
//! assert_eq!(first_solo.number, 11);
//! let planned = &first_solo.planned[0];
//! assert_eq!(planned.mark, Mark::Solo);
//!
//! let item = criterion(rpl.units_source, planned.criterion).expect("in the units");
//! assert_eq!(item.reference, planned.reference);
//! ```

/// A document the data was read from, as `sources.json` lists it. A training
/// record cites its [`id`](Self::id).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Source {
    pub id: &'static str,
    pub kind: SourceKind,
    pub title: &'static str,
    /// The publisher's reference: the MOS's title id on the Federal Register
    /// of Legislation, or CASA's document number.
    pub reference: &'static str,
    /// For a MOS compilation, the Register's id for it (`F2025C00050`), which
    /// the UUIDv5 of an item first appearing in it is made from.
    pub register_id: Option<&'static str>,
    pub version: &'static str,
    /// When the version took effect (a compilation) or was issued (a syllabus).
    pub date: &'static str,
    pub url: &'static str,
    /// The files read, with their SHA-256.
    pub files: &'static [SourceFile],
    /// When it was read.
    pub read: &'static str,
    pub licence: &'static str,
    pub attribution: &'static str,
    /// What reading it into JSON changed, as the licence asks to be indicated.
    pub changes: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    MosCompilation,
    SampleSyllabus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceFile {
    pub name: &'static str,
    pub sha256: &'static str,
}

/// A unit of competency (MOS 8.5): its description (clause 1), its elements
/// and their performance criteria (clause 2), its range of variables (clause
/// 3) and its underpinning knowledge (clause 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    pub id: &'static str,
    /// The unit code (`A3`).
    pub reference: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub elements: &'static [Element],
    pub range_of_variables: &'static [Item],
    pub underpinning_knowledge: &'static [Item],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element {
    pub id: &'static str,
    /// `A3.2`.
    pub reference: &'static str,
    pub title: &'static str,
    /// Paragraphs the MOS sets before the element's criteria, unlettered
    /// ("This element only applies to a single-engine aeroplane:").
    pub lead_in: &'static [&'static str],
    pub criteria: &'static [Item],
}

/// A performance criterion, an item of the range of variables or of the
/// underpinning knowledge, or a sub-item listed under one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    /// `A3.2(d)`, `A3.2(d)(i)`; `A3 3(a)` for clause 3, `A3 4(a)` for clause 4.
    pub reference: &'static str,
    /// As the MOS words it, with its closing punctuation.
    pub text: &'static str,
    pub items: &'static [Item],
}

/// A sample syllabus: its lessons, the criteria each plans, and the scale
/// they are graded on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Syllabus {
    /// Its source's id.
    pub source: &'static str,
    /// The id of the MOS compilation its criteria are read through.
    pub units_source: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub scale: Scale,
    pub lessons: &'static [Lesson],
}

/// The performance standards of a syllabus's key, word for word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    pub id: &'static str,
    pub heading: &'static str,
    pub levels: &'static [Level],
    /// The level that is the final competency standard.
    pub final_standard: &'static str,
    /// The key's footnotes.
    pub notes: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub level: &'static str,
    pub words: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lesson {
    pub number: u32,
    pub title: &'static str,
    pub phase: u32,
    pub dual_hours: f64,
    pub solo_hours: f64,
    pub instrument_hours: f64,
    pub planned: &'static [Planned],
}

/// A criterion, or a sub-item under one, that a lesson plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Planned {
    /// The [`Item::id`] in the syllabus's units.
    pub criterion: &'static str,
    pub reference: &'static str,
    pub mark: Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The standard required, one of the scale's levels.
    Standard(&'static str),
    /// The matrix's `S`: practised solo in this lesson. It is not a grade.
    Solo,
}

include!(concat!(env!("OUT_DIR"), "/packaged.rs"));

/// Every source, as `sources.json` lists them.
pub fn sources() -> &'static [Source] {
    &SOURCES
}

pub fn source(id: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.id == id)
}

/// The units read from a MOS compilation, by its source id, in byte order of
/// their codes.
pub fn units(compilation: &str) -> Option<&'static [Unit]> {
    COMPILATIONS
        .iter()
        .find(|(id, _)| *id == compilation)
        .map(|(_, units)| *units)
}

/// A unit, by its code, in a compilation.
pub fn unit(compilation: &str, code: &str) -> Option<&'static Unit> {
    units(compilation)?.iter().find(|u| u.reference == code)
}

/// A performance criterion, or a sub-item under one, by its id, in a
/// compilation.
pub fn criterion(compilation: &str, id: &str) -> Option<&'static Item> {
    fn find(items: &'static [Item], id: &str) -> Option<&'static Item> {
        items.iter().find_map(|i| {
            if i.id == id {
                Some(i)
            } else {
                find(i.items, id)
            }
        })
    }
    units(compilation)?
        .iter()
        .flat_map(|u| u.elements)
        .find_map(|e| find(e.criteria, id))
}

pub fn syllabuses() -> &'static [Syllabus] {
    &SYLLABUSES
}

/// A syllabus, by its source id.
pub fn syllabus(source: &str) -> Option<&'static Syllabus> {
    SYLLABUSES.iter().find(|s| s.source == source)
}

// Compiles and runs the README's examples with the doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
