# openscenario-cli

`openscenario-cli` is a command-line tool for OpenSCENARIO 1.3 files. It uses the library
[`openscenario-rs`](https://crates.io/crates/openscenario-rs).

## Commands

```bash
openscenario-cli inspect scenario.xosc
openscenario-cli validate scenario.xosc
```

- `inspect` prints a description of the scenario. It takes `--format text|json` and `--quiet`.
- `validate` checks each file against the schema and the semantic rules. It takes `--recursive`,
  `--format human|json`, `--schema <path>` and `--quiet`.

Exit codes of `validate`:

| Code | Meaning |
|---|---|
| 0 | No finding has the severity `Error`. Warnings do not change the code. |
| 1 | One or more findings have the severity `Error`. |
| 2 | The tool failed: a file is missing, the schema does not load, or the arguments are wrong. |

`inspect` exits with 0, or with 2 if the file is missing or does not parse.

## Install

```bash
cargo install --locked openscenario-cli
```

The build needs these system packages:

- `libxml2`
- `pkg-config`
- `libclang`

The XSD check uses `libxml2`. Its Rust binding runs `bindgen`, and `bindgen` needs `libclang`.

## More information

The [user guide](https://github.com/RI-SE/openscenario-rs/blob/main/docs/user_guide.md) has
more detail and examples.

## Licence

MPL-2.0. The file `LICENSE` has the text.
