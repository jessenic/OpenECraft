# ADR 0005: Schema registry with custom properties

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30; amended 2026-12-03 (storage of values, property IDs, order of resolution: [Amendment](#amendment-2026-12-03)) |
| **Roadmap item** | [0.5](../roadmap/phase-0-decisions.md#0-5) |

## Context

As of 2026-11-30, properties were Rust struct fields in `crates/openecraft-core/src/model/` plus a property catalog in
`crates/openecraft-core/src/properties.rs` and `props.rs`. A user cannot add a property of their own to a device or a
function without a code change; the project file dropped fields it did not know on save, so a newer file lost data in an
older app (since then `PropDef.extra` and the property rows keep them). Tables, filters, reports and MCP list properties from separate tables.

## Decision

Every property, built-in or custom, is a definition in one schema registry
([properties.md#property-definitions](../architecture/properties.md#property-definitions)).

- A definition has a hidden ID, a dotted namespaced name (`core.device.rated_voltage`, `acme.motor.duty_cycle`), the
  object kinds it applies to, a value type, a unit group (values stored in SI), the input kind (free, list, block
  property), default, bounds, pattern, protection, override levels and more. Names are editable; references use the ID.
- A custom property has the same powers as a built-in one: it appears in dialogs, tables, reports, filters, formats and
  MCP with no code. It can hold an entered value or be a block property computed by a format
  ([ADR 0007](0007-format-language.md)).
- Values are written in each object's own record, keyed by property ID ([Amendment](#amendment-2026-12-03)); an
  in-memory index by property serves tables, filters and reports.
- Definitions are library items, exported and imported as files, and travel with macros; a project setting decides
  whether definitions that arrive with a macro are accepted.
- Changing a value type or object kinds happens only in a versioned upgrade step that converts stored values
  ([versions.md](../architecture/versions.md#schema-evolution-and-versions)). Unknown properties of a newer file are kept. *(Amended 2026-12-03: a file of a newer format is not opened at all,
  [D-R5](../roadmap/decisions.md#d-r5).)*
- Values resolve in the fixed order of [properties.md](../architecture/properties.md#property-definitions) (own, device,
  region, symbol, part, page, project, default); the result is never stored.

## Consequences

- Positive: user and company properties without releases; one source for UI, reports, filters, formats and agents;
  no silent data loss.
- Positive: a rename of a property touches one line, its definition.
- Negative: values keyed by property ID are slower to read than struct fields; hot properties need the in-memory
  index and the benchmark budget ([speed.md](../architecture/speed.md)).
- Negative: the registry is a new contract: type and unit changes are upgrade steps.
- Rules out: properties that exist only as struct fields and per-feature property tables.

## Amendment 2026-12-03

After [ADR 0015](0015-json-project-store.md) (JSON files are the one store) and the review of 2026-12-03:

- **Values per object.** A property value is written in the JSON record of the object it belongs to, keyed by the
  property's ID, not in a project-wide list of property rows (today `property_rows`, `prop_rows.rs`). A property edit
  then changes and rewrites only the file of that object's group ([plan 3.25](../roadmap/plans/3-25-readable-files.md)),
  and the incremental queries see it as a change of that object. There are no columns.
- **Property IDs are ObjectIds.** A property definition's ID is an ObjectId like every object's
  ([ADR 0001](0001-object-ids.md)), written `"client.counter"` in files, not a `u32` with a range per client
  (`PropId`, `FIRST_CUSTOM = 1 << 16` today, which caps a client at 65,536 custom properties). Built-in properties
  keep fixed IDs of client 0.
- **One order of resolution,** the table in [properties.md](../architecture/properties.md#property-definitions); it
  matches the code's `CHAIN` (symbol before part, project before default), with the region level added when regions
  are built.

## Alternatives considered

- **Free-form key-value bag per object.** Flexible, but no types, units, bounds, translation or indexing.
- **Keep struct fields, add one custom text field.** Cheap, but a custom property would never match a built-in one.
- **Schema per project only.** Properties could not be shared through libraries and standards.

## Links

- [properties.md](../architecture/properties.md), [versions.md](../architecture/versions.md#schema-evolution-and-versions)
- [Roadmap 0.5](../roadmap/phase-0-decisions.md#0-5)
- Related: [ADR 0001](0001-object-ids.md), [ADR 0006](0006-standards-as-library-items.md)
