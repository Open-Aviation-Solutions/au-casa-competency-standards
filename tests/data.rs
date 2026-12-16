// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Readings checked against the sources by hand, so that a regenerated file
//! that departs from them fails here.

use au_casa_competency_standards::{criterion, source, syllabus, unit, units, Mark};

const MOS: &str = "part61-mos-F2025C00050";
const RPL: &str = "rpl-a-part-141-v2.1";

#[test]
fn the_compilation_holds_the_units_the_syllabus_plans() {
    let codes: Vec<&str> = units(MOS)
        .expect("packaged")
        .iter()
        .map(|u| u.reference)
        .collect();
    assert_eq!(
        codes,
        ["A1", "A2", "A3", "A4", "A5", "A6", "C1", "C2", "C3", "C4", "C5", "IFF", "NTS1", "NTS2"]
    );
    assert_eq!(
        source(MOS).expect("listed").register_id,
        Some("F2025C00050")
    );
}

#[test]
fn items_keep_the_mos_s_letters_and_words() {
    let a5 = unit(MOS, "A5").expect("packaged");
    let stall = &a5.elements[0].criteria[2].items[3].items[0];
    assert_eq!(stall.reference, "A5.1(c)(iv)(A)");
    assert_eq!(stall.text, "straight and level flight;");
    assert_eq!(
        a5.elements[1].lead_in,
        ["This element only applies to a single-engine aeroplane:"]
    );

    // C2.2's lead-in is unlettered, so its first criterion is (a).
    let c2 = unit(MOS, "C2").expect("packaged");
    assert_eq!(c2.elements[1].title, "Perform pre-fight inspection");
    assert_eq!(c2.elements[1].criteria[0].reference, "C2.2(a)");
    assert!(c2.elements[1].criteria[0]
        .text
        .starts_with("identify and secure equipment"));

    let a1 = unit(MOS, "A1").expect("packaged");
    assert_eq!(
        a1.underpinning_knowledge[10].items[1].reference,
        "A1 4(k)(ii)"
    );
}

#[test]
fn the_scale_is_the_key_word_for_word() {
    let scale = syllabus(RPL).expect("packaged").scale;
    let levels: Vec<(&str, &str)> = scale.levels.iter().map(|l| (l.level, l.words)).collect();
    assert_eq!(
        levels,
        [
            ("3", "Has received training in the element, however is not able to consistently demonstrate competency to the standard required for qualification issue."),
            ("2", "Demonstrates a developing level of proficiency and is deemed safe to conduct solo practice under direct supervision *."),
            ("1", "Achieves competency to the standard required for qualification issue."),
        ]
    );
    assert_eq!(scale.final_standard, "1");
    assert_eq!(
        scale.notes,
        ["*Solo operations for authorised sequences only"]
    );
}

#[test]
fn the_solo_lessons_plan_only_solo_marks_and_the_others_none() {
    let rpl = syllabus(RPL).expect("packaged");
    assert_eq!(rpl.lessons.len(), 30, "the flight test is not a lesson");
    for lesson in rpl.lessons {
        let solo = lesson.dual_hours == 0.0 && lesson.solo_hours > 0.0;
        for planned in lesson.planned {
            assert_eq!(
                planned.mark == Mark::Solo,
                solo,
                "lesson {}, {}",
                lesson.number,
                planned.reference
            );
        }
    }
    let marked = |n: usize| rpl.lessons[n - 1].planned.len();
    assert_eq!(
        [11, 13, 15, 21, 25, 29].map(marked),
        [16, 16, 16, 8, 22, 25]
    );
    assert!(rpl.lessons[10]
        .planned
        .iter()
        .all(|p| p.reference.starts_with("A3.6")));
}

#[test]
fn a_criterion_with_sub_items_is_planned_through_them() {
    let rpl = syllabus(RPL).expect("packaged");
    let lesson17 = &rpl.lessons[16];
    let refs: Vec<&str> = lesson17.planned.iter().map(|p| p.reference).collect();
    assert!(!refs.contains(&"NTS2.2(c)"));
    for sub in ["NTS2.2(c)(i)", "NTS2.2(c)(ii)", "NTS2.2(c)(iii)"] {
        let planned = lesson17
            .planned
            .iter()
            .find(|p| p.reference == sub)
            .expect("planned");
        assert_eq!(planned.mark, Mark::Standard("3"));
        assert_eq!(
            criterion(MOS, planned.criterion)
                .expect("in the units")
                .reference,
            sub
        );
    }
}

#[test]
fn a_matrix_row_worded_otherwise_plans_the_item_in_its_place() {
    // The matrix's "taxi the aeroplane along the centre of the taxiway" stands
    // where A1.2(f) does.
    let rpl = syllabus(RPL).expect("packaged");
    let lesson1 = &rpl.lessons[0];
    let planned = lesson1
        .planned
        .iter()
        .find(|p| p.reference == "A1.2(f)")
        .expect("planned");
    assert_eq!(planned.mark, Mark::Standard("3"));
    let item = criterion(MOS, planned.criterion).expect("in the units");
    assert_eq!(
        item.text,
        "maintain the aircraft on the taxiway centreline;"
    );
}
