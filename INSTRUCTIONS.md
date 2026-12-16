# au-casa-competency-standards — Working Instructions

CASA's competency standards, read into JSON, and a Rust crate that builds them
into statics: the units of competency of Part 61 MOS Schedule 2, and the
planning matrices of CASA's sample syllabuses. The format, the ids, the
releases and the licence were decided in pilot-training's
[ADR 0003](https://github.com/Open-Aviation-Solutions/pilot-training/blob/main/ADRs/0003-competency-data-repository.md);
the spellings it left to this repository were settled on
[#1](https://github.com/Open-Aviation-Solutions/au-casa-competency-standards/issues/1).

## Purpose and scope

In scope: CASA's documents as they are written: the units, the syllabuses'
lessons, scales and planned criteria, and the sources they were read from.

Out of scope: how CASA's rules read them (assessment types, the final
competency standard met on two separate flights), which is au-casa's; and the
neutral models, which are `training-shared-kernel`'s.

## The files

- `sources.json`: each source once, with the SHA-256 of each file read. Its
  `id` is what a training record cites, so it is never changed once released.
  A MOS compilation's is `part61-mos-` and the Register's id for it
  (`part61-mos-F2025C00050`); a syllabus's is its id and version
  (`rpl-a-part-141-v2.1`).
- `units/<source id>/<unit code>.json`: one file per unit, under the
  compilation it was read from.
- `syllabuses/<source id>.json`: one file per syllabus version. Its
  `units_source` names the compilation its criteria are read through.
- **Every source version stays.** A new compilation is a new directory under
  `units/`, and a new syllabus version a new file, beside the old: records
  read old versions through the one release they have. Nothing released is
  removed.
- `schemas/` (JSON Schema, draft 2020-12): one for each kind of file.
  `make schema-check` checks the files against them, and `make test`, and so
  `make check`, runs the same test. What a schema cannot say (each file sits
  under its source; references follow the MOS's numbering; no id is repeated
  in a compilation; each planned criterion is in the units, by id and
  reference, and has no sub-items) is checked by `build.rs`, so files that
  break it do not build.
- `build.rs` turns the files into statics that `src/lib.rs` includes.
  `serde_json` is a build-dependency only: nothing parses JSON when the crate
  runs. Keep it so.

## Ids

- An item (a unit, an element, a criterion, a sub-item, an item of the range
  of variables or of the underpinning knowledge) has an id assigned once and
  kept. At the item's first load it is the UUIDv5, under the repository's
  namespace, of the register id of the compilation it first appears in, a
  space, and its reference there: `F2025C00050 A3.2(d)`.
- **The namespace** is `856e6f8f-57e5-5474-a2d1-d86341949e47`, the UUIDv5 of
  `https://github.com/Open-Aviation-Solutions/au-casa-competency-standards`
  under RFC 9562's URL namespace. `tests/ids.rs` holds it too, and checks that
  every id was made so or carried forward from an earlier compilation.
- **References** are the MOS's labels in that compilation: unit `A3`, element
  `A3.2`, criterion `A3.2(d)`, sub-items `A3.2(d)(i)` and `A5.1(c)(iv)(A)`.
  Clause 3's items (range of variables) are `A3 3(a)`, and clause 4's
  (underpinning knowledge) `A3 4(a)`, by the MOS's clause numbers.
- **A later compilation carries ids forward**: an item it renumbers keeps its
  id under its new reference. Whether a reworded criterion is the same item
  is the maintainer's judgement, recorded in the data, not inferred from the
  text. A new item gets the UUIDv5 of the new compilation's register id and
  its reference there.

## Reading the sources

- **The MOS is read from the Register's API.** The latest compilation, with
  its register id and start date:
  `https://api.prod.legislation.gov.au/v1/versions/find(titleId='F2014L01102',asAtSpecification='latest')`.
  Its files, one per volume and format:
  `https://api.prod.legislation.gov.au/v1/documents?$filter=titleid eq 'F2014L01102' and start eq <start>T00:00:00`.
  Schedule 2 is volume 2, downloaded as
  `https://api.prod.legislation.gov.au/v1/documents(titleid='F2014L01102',start=<start>T00:00:00,retrospectivestart=<start>T00:00:00,rectificationversionnumber=0,type='Primary',uniqueTypeNumber=0,volumeNumber=2,format='Pdf')`
  (or `format='Word'`).
- **An item's letters exist only in the PDF.** In the Word file, (a), (i) and
  (A) are mostly list numbering, which restarts and is switched off
  paragraph by paragraph, and some paragraphs styled as items are unlettered
  (C2.2's "This element is not applicable…", A5.2's "This element only
  applies…"). Read the structure and the letters from the authorised PDF
  (`pdftotext -layout`), and each item's text from the matching Word
  paragraph, which has no line breaks or hyphenation. A non-breaking hyphen in
  the Word file is an element of its own (`w:noBreakHyphen`), not text.
- **Words are the MOS's, slips included** ("plan English" in C1.2(l),
  "pre-fight" in C2.2's title, "Carryout" in A2.4's): a reading is corrected
  only to match its source.
- **A matrix row is matched to its item by its place in its element**, then
  checked by its wording. The matrix's wording differs from the compilation's
  in places ("taxi the aeroplane along the centre of the taxiway" stands
  where A1.2(f) reads "maintain the aircraft on the taxiway centreline").
- **A criterion with sub-items is planned through them**, not itself (ADR
  0003, "What a record grades"); the build refuses it. The RPL(A) matrix
  grades NTS2.2(c) as well as its sub-items, at the same standards in the
  same lessons, and only the sub-items are kept.
- **`S` is a solo mark, not a grade** (`"solo": true`). The flight test is
  not a lesson, and is left out of a syllabus's lessons.
- Downloads are untrusted: put each in a new empty directory, and run any
  script that reads them with `python3 -I`, kept elsewhere.

## Conventions

- **Discuss before implementing**: a design decision is discussed in an issue
  first, and the issue records what was decided.
- **The MPL notice heads each code file** (`src/`, `tests/`, `build.rs`,
  `Cargo.toml`, the `Makefile`, `.github/workflows/`), in its comment syntax;
  JSON has none, so each schema says it in its `description`. The data files
  are under CC BY 4.0, not the MPL, and carry no notice (see README.md,
  "Licence"). `make license-add` adds the notice to each tracked file that has
  none (so `git add` a new file first), and `make license-check`, part of
  `make check`, runs `addlicense -check` over the tracked files. Neither
  covers the `Makefile`, which addlicense does not recognise.

## Releasing

Bump `version` in `Cargo.toml` in the pull request that changes the data, the
schemas or the crate, update `Cargo.lock` to match (`cargo update
--workspace`; `make check` runs cargo with `--locked`, so a stale one fails),
and merge it: that is the release (ADR 0003, "Releases"):

- a **patch** for a citation corrected, or a reading corrected to match its
  source, made in place; a correction that changes which item an id refers to
  gives a new id instead;
- a **minor** version for a unit, syllabus or source version added, any id
  added, or the schemas extended;
- a **major** version for the schemas changed incompatibly, as records cite
  them.

Ids and released source versions are never removed: a criterion a new
compilation drops is absent from that compilation's file, and the older file
still holds it.

On each push to `main`, the Release workflow (`.github/workflows/release.yml`)
asks crates.io whether `Cargo.toml`'s version is there yet. When it is not,
it runs `make check`, publishes it through trusted publishing (no crates.io
token is kept in the repository), and tags the commit `v<version>`. Don't push
version tags by hand: nothing runs on them. The one exception: if a version is
on crates.io but the workflow failed to push its tag, the maintainer tags that
merge commit `v<version>` by hand.

Only `main` can release: the publishing job runs in the `release` environment,
which GitHub allows only on `main`, and crates.io's trusted publisher accepts
only that environment. The first release, `0.1.0`, is published by hand from
`main` by the maintainer, since crates.io's trusted publishing can only be set
up for a crate it already has.

What is published is `Cargo.toml`'s `include` list: the source and tests,
`build.rs`, the data, the schemas, the README and the licence. A file the
build or the tests read goes on that list, or the published crate does not
build; `cargo publish --dry-run --locked` builds it as crates.io would.

## Commands

```sh
make dev            # build the crate
make test           # cargo test
make schema-check   # check the data files against their schemas
make lint           # cargo clippy -- -D warnings
make fmt            # cargo fmt
make license-add    # add the MPL notice where a tracked file has none
make license-check  # addlicense -check over the tracked files
make check          # lint + fmt check + licence headers + schemas + tests
```
