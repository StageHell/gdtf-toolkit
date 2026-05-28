# gdtf-toolkit

A Rust toolkit for parsing **General Device Type Format** (GDTF) v1.2 fixture description files.

GDTF is an XML-based open standard for describing moving lights and other entertainment fixtures. A `.gdtf` file is a ZIP archive containing a `description.xml` at its root.

## Usage

```toml
[dependencies]
gdtf-toolkit = "0.1"
```

### Parse a `.gdtf` file

```rust
use std::path::Path;
use gdtf_toolkit::parse_gdtf_file;

let gdtf = parse_gdtf_file(Path::new("MyFixture.gdtf"))?;
println!("{} - {}", gdtf.fixture_type.manufacturer, gdtf.fixture_type.name);
```

### Parse raw XML

```rust
use gdtf_toolkit::parse_gdtf_from_xml;

let xml = std::fs::read("description.xml")?;
let gdtf = parse_gdtf_from_xml(&xml)?;
println!("Data version: {}", gdtf.data_version);
```

## Data model

```
Gdtf
└── FixtureType
    ├── AttributeDefinitions   – feature groups & DMX attribute definitions
    ├── Wheels                 – colour/gobo/animation wheels
    ├── PhysicalDescriptions   – emitters, CRI, connectors, DMX profiles
    ├── Models                 – 3-D model file references
    ├── Geometries             – recursive geometry tree (body/yoke/beam/…)
    ├── DMXModes               – DMX channel & function mappings
    ├── Revisions              – change history
    ├── FTPresets              – factory presets (reserved for future use)
    └── Protocols              – RDM / Art-Net / sACN / OSC / CITP settings
```

## Modules

| Module | Contents |
|--------|----------|
| `gdtf_model::basic_types` | Scalar value types (`Float`, `Name`, `Matrix`, `Node`, `DmxAddress`, `ColorCie`, …) |
| `gdtf_model::types` | GDTF XML section types (`FixtureType`, `Geometries`, `Wheels`, `DmxModes`, …) |
| `gdtf_model::gdtf` | Root [`Gdtf`](https://docs.rs/gdtf_parser/latest/gdtf_parser/gdtf_model/gdtf/struct.Gdtf.html) struct |
| `gdtf_model::resources` | Runtime resource store for embedded files |

## Feature coverage

Supports the full GDTF v1.2 (Draft 1) specification including:

- All geometry types (Beam, Display, Structure, Support, Laser, WiringObject, …)
- Geometry references with DMX break overrides
- Pin patches for wiring objects
- Laser protocols
- Support rope offset
- Power consumption, operating temperature, weight, leg height
- DMX modes, breaks, offsets, channel functions, relations, macros
- Wheels with slots, facets, animation systems
- Emitters, filters, spectral measurements, CRI groups
- DMX profile curves (polynomial coefficients)
- Color spaces, gamuts
- Connectors with gender and DMX break
- Attribute definitions with features, activation groups
- RDM, Art-Net, sACN, OSC, CITP protocols
- Type-safe `Name` with character validation
- Type-safe `Float`, `Int`, `Uint`, `Hex`, `DmxValue`, `DmxAddress`

## License

MIT OR Apache-2.0
