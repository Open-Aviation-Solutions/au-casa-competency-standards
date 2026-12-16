// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Each data file fits its schema, and the schemas refuse what they should.

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

fn validator(schema: &str) -> jsonschema::Validator {
    let text = fs::read_to_string(Path::new("schemas").join(schema)).expect("the schema is there");
    let schema: Value = serde_json::from_str(&text).expect("the schema is JSON");
    jsonschema::draft202012::new(&schema).expect("the schema is a valid schema")
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("readable")).expect("JSON")
}

fn errors(validator: &jsonschema::Validator, value: &Value, path: &Path) -> Vec<String> {
    validator
        .iter_errors(value)
        .map(|e| format!("{}: {} at {}", path.display(), e, e.instance_path()))
        .collect()
}

/// Every JSON file directly under `dir`, or one directory below it.
fn files(dir: &str) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("the directory is there") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(
                fs::read_dir(&path)
                    .expect("readable")
                    .map(|e| e.expect("an entry").path()),
            );
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn every_data_file_fits_its_schema() {
    let mut all = Vec::new();
    let sources = Path::new("sources.json");
    all.extend(errors(
        &validator("sources.schema.json"),
        &read(sources),
        sources,
    ));
    let units = validator("unit.schema.json");
    for path in files("units") {
        all.extend(errors(&units, &read(&path), &path));
    }
    let syllabuses = validator("syllabus.schema.json");
    for path in files("syllabuses") {
        all.extend(errors(&syllabuses, &read(&path), &path));
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

fn a3() -> Value {
    read(Path::new("units/part61-mos-F2025C00050/A3.json"))
}

fn rpl() -> Value {
    read(Path::new("syllabuses/rpl-a-part-141-v2.1.json"))
}

#[test]
fn the_unit_schema_refuses_an_unknown_field() {
    let mut unit = a3();
    unit["elements"][0]["criteria"][0]["grade"] = json!("1");
    assert!(!validator("unit.schema.json").is_valid(&unit));
}

#[test]
fn the_unit_schema_refuses_an_id_that_is_not_a_uuidv5() {
    let mut unit = a3();
    unit["elements"][0]["id"] = json!("6ba7b810-9dad-11d1-80b4-00c04fd430c8");
    assert!(!validator("unit.schema.json").is_valid(&unit));
}

#[test]
fn the_unit_schema_accepts_the_labels_the_mos_runs_on_to() {
    for label in [
        "A3.2(za)",
        "A3.2(zza)",
        "A3.2(d)(xl)",
        "A3.2(d)(ii)(ZA)",
        "A3.2(d)(i)(ZZA)",
    ] {
        let mut unit = a3();
        unit["elements"][1]["criteria"][3]["reference"] = json!(label);
        assert!(validator("unit.schema.json").is_valid(&unit), "{label}");
    }
}

#[test]
fn the_unit_schema_refuses_labels_that_run_on_wrongly() {
    for label in ["A3.2(aa)", "A3.2(?20)", "A3.2(d)(ab)", "A3.2(d)(i)(AA)"] {
        let mut unit = a3();
        unit["elements"][1]["criteria"][3]["reference"] = json!(label);
        assert!(!validator("unit.schema.json").is_valid(&unit), "{label}");
    }
}

#[test]
fn the_unit_schema_refuses_a_reference_spelt_otherwise() {
    let mut unit = a3();
    unit["elements"][1]["criteria"][3]["reference"] = json!("A3.2.d");
    assert!(!validator("unit.schema.json").is_valid(&unit));
}

#[test]
fn the_syllabus_schema_refuses_both_a_standard_and_solo() {
    let mut syllabus = rpl();
    syllabus["lessons"][0]["planned"][0]["solo"] = json!(true);
    assert!(!validator("syllabus.schema.json").is_valid(&syllabus));
}

#[test]
fn the_syllabus_schema_refuses_solo_false() {
    let mut syllabus = rpl();
    let planned = &mut syllabus["lessons"][0]["planned"][0];
    planned
        .as_object_mut()
        .expect("an object")
        .remove("standard");
    planned["solo"] = json!(false);
    assert!(!validator("syllabus.schema.json").is_valid(&syllabus));
}

#[test]
fn the_sources_schema_refuses_a_short_sha256() {
    let mut sources = read(Path::new("sources.json"));
    sources["sources"][0]["files"][0]["sha256"] = json!("349078015109efda");
    assert!(!validator("sources.schema.json").is_valid(&sources));
}
