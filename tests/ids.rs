// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Each id is the UUIDv5 its first load made, or was carried forward from an
//! earlier compilation (INSTRUCTIONS.md, "Ids").

use std::collections::BTreeSet;

use au_casa_competency_standards::{sources, units, Item, SourceKind, Unit};
use uuid::Uuid;

/// The repository's namespace, as INSTRUCTIONS.md records it.
const NAMESPACE: &str = "856e6f8f-57e5-5474-a2d1-d86341949e47";
const REPOSITORY: &str = "https://github.com/Open-Aviation-Solutions/au-casa-competency-standards";

#[test]
fn the_namespace_is_the_uuidv5_of_the_repository_s_address() {
    let made = Uuid::new_v5(&Uuid::NAMESPACE_URL, REPOSITORY.as_bytes());
    assert_eq!(made.to_string(), NAMESPACE);
}

fn all(unit: &Unit) -> Vec<(&'static str, &'static str)> {
    fn items(list: &'static [Item], out: &mut Vec<(&'static str, &'static str)>) {
        for item in list {
            out.push((item.id, item.reference));
            items(item.items, out);
        }
    }
    let mut out = vec![(unit.id, unit.reference)];
    for element in unit.elements {
        out.push((element.id, element.reference));
        items(element.criteria, &mut out);
    }
    items(unit.range_of_variables, &mut out);
    items(unit.underpinning_knowledge, &mut out);
    out
}

#[test]
fn each_id_was_made_at_its_first_load_or_carried_forward() {
    let namespace = Uuid::parse_str(NAMESPACE).expect("a UUID");
    let mut compilations: Vec<_> = sources()
        .iter()
        .filter(|s| s.kind == SourceKind::MosCompilation)
        .collect();
    compilations.sort_by_key(|s| s.date);
    let mut earlier: BTreeSet<&str> = BTreeSet::new();
    let mut wrong = Vec::new();
    for compilation in compilations {
        let register_id = compilation.register_id.expect("a compilation has one");
        let here: Vec<_> = units(compilation.id)
            .unwrap_or_default()
            .iter()
            .flat_map(all)
            .collect();
        for (id, reference) in &here {
            let made = Uuid::new_v5(&namespace, format!("{register_id} {reference}").as_bytes());
            if !earlier.contains(id) && made.to_string() != *id {
                wrong.push(format!(
                    "{} {reference}: {id} is not {made}",
                    compilation.id
                ));
            }
        }
        earlier.extend(here.iter().map(|(id, _)| *id));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
