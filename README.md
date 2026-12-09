# openscenario-rs

<p align="center">
<img src="docs/assets/openscenario-rs-badge-vertical.svg" alt="openscenario-rs logo" width="160"/>
</p>

A Rust library for parsing, validating, and manipulating [OpenSCENARIO](https://www.asam.net/standards/detail/openscenario/) files.

[![Crates.io](https://img.shields.io/crates/v/openscenario-rs)](https://crates.io/crates/openscenario-rs)
[![Documentation](https://docs.rs/openscenario-rs/badge.svg)](https://docs.rs/openscenario-rs)
[![License](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)

## Features

- Parse and serialize `.xosc` files (scenarios, catalogs, parameter variations)
- Type-safe data model covering actions, conditions, entities, and distributions
- Parameter resolution with mathematical expression support (`${param + 1}`)
- Catalog loading and reference resolution
- Optional builder API for programmatic scenario construction (`--features builder`)
- Optional schema validation and scenario analysis (`--features validation`, `--features analysis`)
- A command-line tool, `openscenario-cli`, with the commands `inspect` and `validate`

### Cargo features

No feature is on by default.

| Feature | What it adds | System library |
|---|---|---|
| `builder` | `openscenario_rs::builder`: typestate construction of scenarios | none |
| `validation` | `openscenario_rs::validation`: XSD check with the embedded schema, and the report of all findings | `libxml2`, `pkg-config` and `libclang` |
| `analysis` | `openscenario_rs::analysis`: a description of a scenario as data, and a text report | none |

## Supported OpenSCENARIO version

This crate targets **OpenSCENARIO 1.3**, as defined by the bundled schema in
[`Schema/OpenSCENARIO.xsd`](Schema/OpenSCENARIO.xsd) (1.4 support is planned). Field
optionality follows the XSD: attributes and elements the schema marks optional are `Option<T>`
in the Rust model, and no default values are invented beyond what the schema defines.
Parameter references are supported on every attribute the schema allows them on, enumerations
included — `vehicleCategory="$cat"` parses to `Value::Parameter("cat")` and resolves through
the usual parameter context. Known remaining gaps against the XSD are tracked in
[docs/xsd_gaps.md](docs/xsd_gaps.md).

## Status

Core parsing and serialization is functional. The type model has been audited element by
element against the schema over five conformance passes; what the test corpus proves and what
it does not are recorded in [docs/xsd_gaps.md](docs/xsd_gaps.md), which currently tracks no
open structural gap. Recent changes, including breaking ones, are in
[CHANGELOG.md](CHANGELOG.md).

## Quick Start

```toml
[dependencies]
openscenario-rs = "0.7.0"
```

Requires Rust 1.90 or later. No optional feature is on by default.

### Parsing

```rust
use openscenario_rs::{parse_file, OpenScenarioDocumentType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenario = parse_file("scenario.xosc")?;

    println!("Author: {:?}", scenario.file_header.author);

    match scenario.document_type() {
        OpenScenarioDocumentType::Scenario => {
            if let Some(entities) = &scenario.entities {
                for entity in &entities.scenario_objects {
                    println!("Entity: {:?}", entity.name);
                }
            }
        }
        OpenScenarioDocumentType::Catalog => println!("Catalog file"),
        OpenScenarioDocumentType::ParameterVariation => println!("Parameter variation file"),
        _ => {}
    }

    Ok(())
}
```

### Command-line tool

The crate `openscenario-cli` (folder `cli/`) has two commands. Install it from crates.io, from a
clone of this repository, or run it with Nix. The build needs `libxml2`, `pkg-config` and
`libclang`.

```bash
cargo install --locked openscenario-cli
cargo install --path cli
nix run . -- inspect scenario.xosc
```

```bash
openscenario-cli inspect scenario.xosc
openscenario-cli validate scenario.xosc
```

`inspect` prints a description of the scenario. It takes `--format text|json` and `--quiet`.
`validate` checks each file against the schema and the semantic rules. It takes `--recursive`,
`--format human|json`, `--schema <path>` and `--quiet`.

`validate` has three exit codes, so you can gate a CI job on `$?`:

| Code | Meaning |
|---|---|
| 0 | No finding has the severity `Error`. Warnings do not change the code. |
| 1 | One or more findings have the severity `Error`. |
| 2 | The tool failed: a file is missing, the schema does not load, or the arguments are wrong. |

`inspect` exits with 0, or with 2 if the file is missing or does not parse.

## Modules

- `types/`: OpenSCENARIO data types
- `parser/`: XML parsing, serialization, and semantic validation
- `catalog/`: catalog loading and reference resolution
- `expression/`: expression evaluation
- `builder/`: programmatic scenario construction (feature `builder`)
- `validation/`: XSD schema validation and the report of all findings (feature `validation`)
- `analysis/`: scenario analysis as data (feature `analysis`)

## Testing

```bash
cargo test
cargo test --all-features
```

The full gate – formatting, clippy, both test suites and the four conformance passes – runs
locally as a `pre-push` hook rather than in hosted CI. Enable it once per clone with
`git config core.hooksPath scripts/hooks`; see [CONTRIBUTING.md](CONTRIBUTING.md) for what it
checks and how to bypass it.

## Documentation

Start at the [documentation index](docs/README.md).

- [User Guide](docs/user_guide.md): parsing, values and parameters, catalogs
- [API Reference](docs/api_reference.md): the public surface
- [Builder Guide](docs/builder_guide.md): programmatic construction
- [Type System Guide](docs/type_system_guide.md): how the types map to the XSD
- [Validation Guide](docs/validation_guide.md): the four validation layers
- [XSD Gaps](docs/xsd_gaps.md): the conformance ledger

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). In brief: follow the existing schema-mapping
conventions, add a round-trip test, and keep the conformance gates green.

## License & Attribution

The Rust source code is licensed under the [Mozilla Public License 2.0](LICENSE) (MPL-2.0).

### ASAM OpenSCENARIO Schema

`Schema/OpenSCENARIO.xsd` is published by ASAM e.V. and redistributed unchanged for validation purposes under the [ASAM license terms](https://www.asam.net/license/). See [`Schema/NOTICE`](Schema/NOTICE) for details.

### ALKS Test Scenarios

`tests/data/alks_scenario.xosc` originates from [openMSL/sl-3-1-osc-alks-scenarios](https://github.com/openMSL/sl-3-1-osc-alks-scenarios) (© BMW Group), licensed under [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/). See [`tests/data/NOTICE`](tests/data/NOTICE) for details.

## Acknowledgement

<p align="center">
<img src="docs/assets/synergies.svg" alt="Synergies logo" width="200"/>
</p>

This package is developed as part of the [SYNERGIES](https://synergies-ccam.eu/) project.

<p align="center">
<img src="docs/assets/funded_by_eu.svg" alt="Funded by EU" width="200"/>
</p>

Funded by the European Union. Views and opinions expressed are however those of the author(s) only and do not necessarily reflect those of the European Union or European Climate, Infrastructure and Environment Executive Agency (CINEA). Neither the European Union nor the granting authority can be held responsible for them.
