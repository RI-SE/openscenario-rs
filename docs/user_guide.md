# User guide

`openscenario-rs` reads, writes and constructs [OpenSCENARIO](https://www.asam.net/standards/detail/openscenario/)
files. This guide walks through the library from installation to catalog resolution. It
assumes familiarity with the standard itself and describes only what the crate actually does.

For exhaustive signatures see the [API reference](api_reference.md); for the schema mapping,
the [type system guide](type_system_guide.md).

## Installation

```toml
[dependencies]
openscenario-rs = "0.7.0"
```

No optional feature is on by default:

```toml
openscenario-rs = { version = "0.7.0", features = ["builder", "validation", "analysis"] }
```

| Feature | What it adds | System library |
|---|---|---|
| `builder` | Programmatic construction of scenarios | none |
| `validation` | XSD schema validation with the embedded schema, and the report of all findings | `libxml2`, `pkg-config` and `libclang` |
| `analysis` | A description of a scenario as data, and a text report | none |

The crate requires Rust **1.90** or later. The command-line tool is a separate crate,
`openscenario-cli`. See [Command-line tool](#command-line-tool).

## Three kinds of document

The `.xosc` extension covers three different document shapes, and the crate models all of them
with the same `OpenScenario` root type. Every field but the header is optional, and which
fields are populated is what distinguishes one shape from another:

```rust
use openscenario_rs::{parse_file, OpenScenarioDocumentType};

let document = parse_file("scenario.xosc")?;

match document.document_type() {
    OpenScenarioDocumentType::Scenario => {
        // entities and a storyboard are both present
        if let Some(entities) = &document.entities {
            println!("{} entities", entities.scenario_objects.len());
        }
    }
    OpenScenarioDocumentType::ParameterVariation => {
        println!("parameter variation file");
    }
    OpenScenarioDocumentType::Catalog => {
        println!("catalog file");
    }
    OpenScenarioDocumentType::Unknown => {
        println!("none of the above");
    }
}
```

The predicates `is_scenario()`, `is_parameter_variation()` and `is_catalog()` are available
where a single check reads better than a match.

## Parsing and serializing

```rust
use openscenario_rs::{parse_file, parse_str, serialize_str};

let from_disk = parse_file("scenario.xosc")?;
let from_memory = parse_str(xml)?;

let xml = serialize_str(&from_disk)?;
```

The file-oriented forms in `parser::xml` add `serialize_to_file`, and catalog documents have
their own set: `parse_catalog_file`, `parse_catalog_str`, `serialize_catalog_to_string`,
`serialize_catalog_to_file`.

Serialization prepends the XML declaration and pretty-prints the output, so a document written
back to disk is readable rather than one long line.

### Validated parsing

Each parse function has a `_validated` sibling that runs a structural pre-check first:

```rust
use openscenario_rs::parser::xml::parse_from_file_validated;

let document = parse_from_file_validated("scenario.xosc")?;
```

Be clear on what this buys you. The pre-check confirms the input is non-empty, begins with
`<?xml` or `<`, and contains the substring `OpenSCENARIO`. It turns a confusing serde error
into a clear one when someone hands you a JSON file. It is **not** schema validation, and a
file containing only `<OpenSCENARIO/>` passes it. For real conformance checking see
[validation_guide.md](validation_guide.md).

## Reading a scenario

Entities are `ScenarioObject`s, and the entity kind is a flat set of `Option` fields rather
than an enum:

```rust
if let Some(entities) = &document.entities {
    for object in &entities.scenario_objects {
        let name = object.name.as_literal().map_or("<parameterized>", |v| v);

        if let Some(vehicle) = &object.vehicle {
            println!("{name}: vehicle, category {:?}", vehicle.vehicle_category);
        } else if let Some(pedestrian) = &object.pedestrian {
            println!("{name}: pedestrian, mass {}", pedestrian.mass);
        } else if let Some(catalog_ref) = &object.entity_catalog_reference {
            println!("{name}: from catalog");
        }
    }
}
```

Two details catch people out. `ScenarioObject::name` is an `OSString`, not an
`Option<OSString>` – the schema requires it. And the catalog reference field is named
`entity_catalog_reference`, not `catalog_reference`.

## Values, parameters and expressions

Nearly every attribute in OpenSCENARIO may hold a literal, a `${parameter}` reference, or a
`${expression}`. The crate models this once, in `Value<T>`, rather than per attribute:

```rust
pub enum Value<T> { Literal(T), Parameter(String), Expression(String) }
```

You will meet it through its aliases: `OSString`, `Double`, `Int`, `UnsignedInt`,
`UnsignedShort`, `Boolean` and `DateTime`. Construction takes an owned value, and a parameter
name is given **bare**, without the `${…}` braces:

```rust
use openscenario_rs::types::basic::Double;

let literal = Double::literal(25.0);
let parameter = Double::parameter("vehicle_speed".to_string());
let expression = Double::expression("$vehicle_speed + 10".to_string());
```

Inspection is by three accessors, each returning `None` for the other two variants. There is
no `is_parameter()` predicate:

```rust
if let Some(speed) = literal.as_literal() { /* &f64 */ }
if let Some(name) = parameter.as_parameter() { /* &str */ }
if let Some(expr) = expression.as_expression() { /* &str */ }
```

### Resolution

Resolution takes a plain `HashMap<String, String>`:

```rust
use std::collections::HashMap;

let mut params = HashMap::new();
params.insert("vehicle_speed".to_string(), "30.0".to_string());

let speed: f64 = parameter.resolve(&params)?;
```

A parameter absent from the map, or a substituted value that does not parse into `T`, produces
`Error::ParameterError`. The parameters declared by a document itself are extracted with:

```rust
use openscenario_rs::catalog::extract_scenario_parameters;

let params = extract_scenario_parameters(&document.parameter_declarations);
```

Arithmetic expressions are evaluated separately:

```rust
use openscenario_rs::evaluate_expression;

let result: f64 = evaluate_expression("$vehicle_speed * 2 + 5", &params)?;
```

A parameter is always written `$name` or `${name}`. A bare identifier is a syntax error that says
the `$` is missing. The one name an expression can use without a `$` is the constant `pi`
(3.141592653589793), as in `${65 * pi / 180}`. OpenSCENARIO XML 1.4.0 section 9.2.2 defines it;
the crate accepts it for 1.3 documents as a forward-compatible extension. There is no `e`, and
no uppercase `PI`.

`examples/expression_demo.rs` runs through all three value kinds.

```bash
cargo run --example expression_demo
```

### Resolving a whole document

The map above is flat, and it is the caller's job to fill it. However, ASAM OpenSCENARIO
section 9.1 scopes a parameter to the subtree of the element that declares it, so the right map
depends on where in the document a value sits: a `Maneuver` may redeclare a global
`ego_speed`, and inside that maneuver only the maneuver's value is visible. `parse_str_resolved`
and `parse_file_resolved` apply that rule to the whole document and return it with literal
values in place of every reference and expression:

```rust
use openscenario_rs::{parse_file, parse_file_resolved};

let as_written = parse_file("scenario.xosc")?; // `$ego_speed` stays `Value::Parameter`
let resolved = parse_file_resolved("scenario.xosc")?; // `$ego_speed` becomes its value
```

Resolution runs on the XML before the typed parse, so it covers every attribute of every
element. The rules it applies:

- An element holding `<ParameterDeclarations>` opens a scope for its subtree, including its own
  attributes; the root element's declarations are the globals. The innermost declaration of a
  name wins, and a sibling subtree's declarations are not visible.
- A declaration may reference the declarations before it in the same `<ParameterDeclarations>`
  and those of enclosing elements. A reference to a later declaration, or to itself, is an
  error naming both parameters. Each value is checked against its `parameterType`.
- The `<ParameterDeclarations>` stay in the result, with their own references resolved.
- An expression is evaluated as a Boolean when its outermost operation is `not`, `and`, `or` or
  a comparison, or when it is a lone reference to a `boolean` parameter; otherwise as a number.
- A `<CatalogReference>` is replaced by the catalog entry it names. The element holding the
  reference decides the kind of entry and the `CatalogLocations` directory it is looked up in;
  a relative directory is taken relative to the scenario file (`parse_str_resolved` has no file
  and takes it relative to the working directory). The entry sees only its own declarations,
  as section 9.5 requires ("No other parameters may be referenced from within the catalog").
  Each `<ParameterAssignment>` overrides the default of the declaration it names, and its
  `value` resolves in the scope of the reference, not of the entry. An assignment to a
  parameter the entry does not declare, two assignments to one parameter, a missing entry and
  a reference that reaches itself are errors. The inlined entry keeps its
  `<ParameterDeclarations>`, holding the values that were used.

An undeclared parameter, a failing expression, an invalid declaration or an unresolvable
catalog reference is an error naming
the element path and the source line, for example
`/OpenSCENARIO/Storyboard/Story[@name='Main']/Act[@name='A1']/... (line 212)`.
`parser::resolve::resolve_parameters` returns the resolved XML itself, for callers that want
to inspect or store it; it takes the directory relative catalog paths start from.

A document can still fail the typed parse after resolution succeeds -- an attribute can resolve
to text of the wrong shape for its field, such as a `string` parameter substituted into a
`Double` attribute. This error reports a position in the *resolved* text, not the document as
written, since that is what the typed parser actually reads. Substituting a reference never
adds or removes a line, so outside a catalog reference the two line numbers agree. Inlining a
`<CatalogReference>` does not: the entry replacing it can hold more or fewer lines than the
reference did, shifting every line after it. `parse_str_resolved` and `parse_file_resolved`
therefore translate the position back before reporting it -- to the document's own line when the
failure sits outside any inlined entry, or to the catalog file and the line inside it when the
failure sits within one.

## Catalogs

Catalogs hold reusable vehicles, pedestrians, controllers, trajectories, routes and
environments, referenced from a scenario by catalog name and entry name. `parse_file_resolved`
resolves every reference of a document, as described above. `CatalogManager` loads catalogs
and resolves a single reference built outside a document, by the same rules.

```rust
use openscenario_rs::CatalogManager;

let mut manager = CatalogManager::with_base_path("./scenarios");

if let Some(locations) = &document.catalog_locations {
    manager.discover_and_load_catalogs(locations)?;
}
```

Resolving a reference needs both the reference and the catalog location it should be looked up
in. Such a reference has no enclosing document, so its names and assigned values must be
literal:

```rust
let resolved = manager.resolve_vehicle_reference(&reference, &vehicle_location)?;

let vehicle = &resolved.entity;
println!("resolved from {}", resolved.metadata.catalog_path);
```

`ResolvedCatalog<T>` carries the entity alongside `ResolutionMetadata`, which records the
catalog file it came from, the entry name and the reference's parameter assignments.
The path is `metadata.catalog_path`, not a field on the resolved value itself.

`resolve_controller_reference` and `resolve_pedestrian_reference` follow the same shape.
Circular references are detected during resolution rather than being followed until the stack
runs out.

### Building a reference

`CatalogReference<T>` carries a private type marker, so it cannot be built from a struct
literal outside its module. Use the constructor:

```rust
use openscenario_rs::types::catalogs::references::CatalogReference;

let reference = CatalogReference::new("VehicleCatalog".to_string(), "car_white".to_string());
```

`ParameterAssignment` and `ParameterAssignments`, which carry the values a reference passes
into a parameterized catalog entry, live in `types::catalogs::references` alongside it.

### Catalog files

A catalog file is a full OpenSCENARIO document whose root carries a `Catalog` element, and the
crate parses it as such:

```rust
use openscenario_rs::parse_catalog_file;

let catalog = parse_catalog_file("catalogs/vehicles.xosc")?;

println!("{}: {} entries", catalog.catalog_name(), catalog.entity_count());
for name in catalog.entity_names() {
    println!("  {name}");
}
```

`CatalogFile` also offers `vehicles()`, `controllers()`, `pedestrians()` and the corresponding
`find_*` lookups.

## Constructing scenarios

With the `builder` feature:

```rust
use openscenario_rs::types::catalogs::locations::CatalogLocations;
use openscenario_rs::types::road::RoadNetwork;
use openscenario_rs::ScenarioBuilder;

let scenario = ScenarioBuilder::new()
    .with_header("Basic Highway Scenario", "Builder Demo")
    .with_catalog_locations(CatalogLocations::default())
    .with_road_network(RoadNetwork::default())
    .with_entities()
    .with_storyboard(|sb| sb)
    .build()?;
```

The builder uses a typestate so that a document missing its header or entities does not
compile. `CatalogLocations`, `RoadNetwork` and the storyboard are required too, but by the
schema rather than the type system, so `build()` rejects them at runtime. The empty forms
above are what a scenario with no catalogs and no road file should pass. The
[builder guide](builder_guide.md) covers entities, init actions, storyboards and the detached
style.

## Validation

Four layers exist and they answer different questions. Briefly:

- the **structural pre-check** described above rejects obvious non-documents;
- **XSD schema validation** (`validation` feature) is the one that answers whether a file
  conforms to OpenSCENARIO 1.3;
- **semantic validation** checks cross-references and constraints in a parsed document;
- **per-type `validate()`** checks a single value or choice group.

The schema validator in brief. `XsdValidator::embedded()` uses the schema that is part of the
crate. You do not need a schema file. `validate_xml` returns a `ValidationReport` with the XSD
findings and the semantic findings of one document:

```rust,no_run
use openscenario_rs::validation::XsdValidator;

let mut validator = XsdValidator::embedded()?;
let xml = std::fs::read_to_string("scenario.xosc")?;
let report = validator.validate_xml(&xml)?;

if report.has_errors() {
    for finding in &report.findings {
        println!("{:?} {}: {}", finding.severity, finding.category, finding.message);
    }
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

`Err` means that the tool failed, for example that the schema does not load. A document with
problems gives `Ok` with findings. The full treatment is in [validation_guide.md](validation_guide.md).
The doc tests of `XsdValidator::embedded` and of `validation::validate_xml` check the code of this
section with the compiler.

## Analysis

The `analysis` feature describes a scenario as data. `analyze_file` reads a file and returns a
`ScenarioAnalysis`. `format_text` writes it as a text report:

```rust,no_run
use openscenario_rs::analysis::{analyze_file, format_text};
use std::path::Path;

let analysis = analyze_file(Path::new("scenario.xosc"))?;
println!("{}", format_text(&analysis));
# Ok::<(), openscenario_rs::Error>(())
```

The result types derive `Serialize`, so `serde_json::to_string_pretty(&analysis)` gives JSON.
The init, the acts, the execution flow and the timeline are fields of `StoryboardSummary`.
In `StoryboardSummary`, `init_private_actions` is the number of `<Private>` elements of
`Init/Actions`: one for each entity that has init actions. `init_private_action_count` is the
number of `PrivateAction` elements in all of them.

`expression_analysis` scans every attribute of the document for `${...}` expressions. It
resolves each one in the parameter scope of its element. The `location` of an example is the
element path.
The result types can change in a minor release until version 1.0. The doc test of the
`analysis` module checks this example with the compiler.

## Command-line tool

`openscenario-cli` is in the folder `cli/`. Install it with `cargo install --locked openscenario-cli`.
In a clone, use `cargo install --path cli`, or run it with `nix run . -- <arguments>`. The build
needs `libxml2`, `pkg-config` and `libclang`. The tool has two commands.

```bash
openscenario-cli inspect tests/data/cut_in_101_exam.xosc --quiet
openscenario-cli validate tests/data/cut_in_101_exam.xosc --quiet
```

The output of these two commands:

```text
tests/data/cut_in_101_exam.xosc: Scenario, 3 entities
Summary: 1/1 files valid, 0 errors, 3 warnings
```

`inspect` prints the text report of `analysis::format_text`, or JSON with `--format json`. With
`--quiet` it prints one line.

`validate` takes one or more files, or folders with `--recursive`. It uses the embedded schema,
or the schema from `--schema <path>`. It validates an explicit file whatever its extension.
`--quiet` prints only the summary line, and has no effect with `--format json`. The JSON has the shape
`{"summary": {"total", "valid", "invalid"}, "files": [{"path", "valid", "findings"}]}`.

The exit codes of `validate` are:

| Code | Meaning |
|---|---|
| 0 | No finding has the severity `Error`. Warnings do not change the code. |
| 1 | One or more findings have the severity `Error`. |
| 2 | The tool failed: a file is missing, the schema does not load, or the arguments are wrong. |

You can gate a CI job on `$?` without a parse of the output. `inspect` exits with 0, or with 2 if
the file is missing or does not parse.

## Error handling

Everything fallible returns `openscenario_rs::Result<T>`, aliasing a single `Error` enum. The
variants carry structured context rather than a formatted string, so a caller can react to the
specific failure:

```rust
use openscenario_rs::Error;

match parse_file("scenario.xosc") {
    Ok(document) => { /* ... */ }
    Err(Error::FileNotFound { path }) => eprintln!("no such file: {path}"),
    Err(Error::ParameterNotFound { param, available }) => {
        eprintln!("unknown parameter {param}; known: {available:?}");
    }
    Err(Error::XmlParseError(e)) => eprintln!("malformed XML: {e}"),
    Err(e) => eprintln!("{e}"),
}
```

`Error::EntityNotFound` and `Error::ParameterNotFound` both carry the available names, which
is usually what you want to print. See the [API reference](api_reference.md) for the full list
of variants and their constructor helpers.


## Examples

The `examples/` directory holds runnable programs for each area of the crate:

| Example | Shows |
|---|---|
| `parse` | A general-purpose parse-and-inspect tool |
| `expression_demo` | Literals, parameters and expressions |
| `routing_demo` | Routes, waypoints and trajectories |
| `spatial_conditions_demo`, `simple_spatial_demo` | Spatial conditions |
| `motion_conditions_demo`, `byvalue_conditions_demo` | Condition families |
| `vehicle_components_demo`, `vehicle_axles_demo`, `bounding_box_demo` | Vehicle structure |
| `action_wrappers_demo` | The action wrapper hierarchy |
| `cut_in_scenario_demo`, `alks_scenario_4_1_1_comprehensive` | Complete worked scenarios, built programmatically |

```bash
cargo run --example expression_demo
cargo run --example cut_in_scenario_demo --features builder
```

One caveat: `basic_parsing` reads a hardcoded path that is not in the repository and panics.

## Known limitations

The crate targets OpenSCENARIO 1.3 as defined by the bundled `Schema/OpenSCENARIO.xsd`.

One conformance gap is open and worth knowing about before you hit it: every enumeration in
the schema is a union that also admits a parameter, so `vehicleCategory="${cat}"` is valid
across 75 attributes. A bare Rust enum cannot represent that, and the crate currently rejects
such files. The full conformance ledger, including which parts of the schema the test corpus
never exercises, is in [xsd_gaps.md](xsd_gaps.md).
