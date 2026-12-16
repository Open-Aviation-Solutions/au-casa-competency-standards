# au-casa-competency-standards

CASA's competency standards for flight training, read into JSON and built into
a Rust crate: the units of competency of the Part 61 Manual of Standards
(MOS), Schedule 2, and the planning matrices of CASA's sample syllabuses,
which plan each unit's criteria against lessons. Each item of a unit (the
unit, an element, a performance criterion, a sub-item, an item of the range
of variables or of the underpinning knowledge) has a stable id, so that a
training record graded against it goes on naming it when a later compilation
renumbers it.

It is for training records software, such as
[pilot-training](https://github.com/Open-Aviation-Solutions/pilot-training).
How CASA's rules read the data (AC 61-09's assessment types, and the final
competency standard met on two separate flights) is not done here: that is
[au-casa](https://github.com/Open-Aviation-Solutions/au-casa)'s.

## Status

Early (0.x). What is covered:

- **The units the RPL(A) sample syllabus plans** (C1 to C5, NTS1, NTS2, A1 to
  A6 and IFF), from the MOS compilation `F2025C00050` (in force from 19
  November 2024), in `units/part61-mos-F2025C00050/`.
- **CASA's RPL(A) sample syllabus**, planning matrix version 2.1, in
  `syllabuses/rpl-a-part-141-v2.1.json`: its 30 lessons, its performance
  standards word for word from the matrix's key, and the criteria each lesson
  plans, with the standard required or, in a solo lesson, the matrix's `S`.
- **`sources.json`**: each source once, with the SHA-256 of each file read.
- **The schemas** (`schemas/`, JSON Schema draft 2020-12), which the tests
  check every file against.

Not done yet: the other units of Schedule 2, the other sample syllabuses, and
Schedule 8's flight tolerances.

## Usage

```toml
[dependencies]
au-casa-competency-standards = "0.1"
```

```rust
use au_casa_competency_standards::{criterion, syllabus, unit, Mark};

let rpl = syllabus("rpl-a-part-141-v2.1").expect("packaged");
let stalling = &rpl.lessons[4];
assert_eq!(stalling.title, "Stalling");

// Each planned criterion is read through the compilation the syllabus names.
let planned = &stalling.planned[0];
let item = criterion(rpl.units_source, planned.criterion).expect("in the units");
assert_eq!(item.reference, planned.reference);
assert!(matches!(planned.mark, Mark::Standard(_)));

let a3 = unit("part61-mos-F2025C00050", "A3").expect("packaged");
assert_eq!(a3.title, "Control aeroplane in normal flight");
```

## Where the data comes from

From CASA's documents, read again for this repository: the MOS from the
Federal Register of Legislation, and the sample syllabus from CASA's website.
Each file cites the source it was read from, and `sources.json` says what was
read, when, and with what SHA-256. A new compilation or syllabus version is
added beside the old one, never in its place, since training records cite the
version they were graded against. It is not the MOS, and nothing in it
replaces the MOS or CASA's syllabus.

## Reporting a problem, and contributing

Report a reading that departs from its source, or propose a change, in this
repository's
[issues](https://github.com/Open-Aviation-Solutions/au-casa-competency-standards/issues).

## Development

Requires a Rust toolchain, a C linker (`build-essential` on Debian/Ubuntu) and
`curl`. The first `make check` downloads
[addlicense](https://github.com/google/addlicense)'s release binary into
`.bin/`, and checks it against the checksum pinned in the `Makefile`.

```sh
make help       # list targets
make dev        # build
make test       # run the test suite
make check      # clippy, format check, licence headers, schemas, tests
```

See `INSTRUCTIONS.md` for working conventions.

## Licence

The code (`src/`, `tests/`, `build.rs`, the schemas, the `Makefile` and the
workflows) is under the [Mozilla Public License 2.0](LICENSE); each of those
files carries its notice, or, for a schema, says so in its `description`.

The data (`units/`, `syllabuses/` and `sources.json`) is CASA's and the
Register's material, changed by reading it into JSON, under the
[Creative Commons Attribution 4.0 International Licence](https://creativecommons.org/licenses/by/4.0/):

- **The units of competency:** Based on content from the Federal Register of
  Legislation at 16 December 2026. For the latest information on Australian
  Government legislation please go to https://www.legislation.gov.au.
- **The sample syllabus:** © Civil Aviation Safety Authority, under the
  licence above, as CASA's
  [copyright page](https://www.casa.gov.au/about-us/about-website/copyright)
  gives it.

What was changed in each is in its entry in `sources.json` (`changes`).
