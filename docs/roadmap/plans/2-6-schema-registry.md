# Plan 2.6: Schema registry with custom properties, property paths and units

Roadmap item [2.6](../phase-2-object-model.md#2-6) (size L, needs 0.5 and 2.1). Decision:
[ADR 0005](../../adr/0005-schema-registry.md). Design: [properties.md](../../architecture/properties.md#property-definitions),
[storage.md](../../architecture/storage.md) (files, speed), [versions.md](../../architecture/versions.md#schema-evolution-and-versions).
This plan assumes item 2.1 (hidden ObjectIds, file format 3, client table, branch `feat/object-ids-format-3`) has landed.
Cited code is the checkout `.claude/worktrees/objectids` (base `fe9b5020`).

## Goal and done-when

Every property, built-in or custom, is one definition in a schema registry with a hidden permanent ID, a dotted name,
object kinds, a value type, a unit group (SI storage), input kind, default, bounds, pattern, protection and override
levels. Values are keyed by (object ID, property ID): a sorted list in memory, a JSON object per object in the files
([ADR 0005 amendment](../../adr/0005-schema-registry.md#amendment-2026-12-03)). Roadmap done-when: **a custom property with a unit is added,
stored, queried and shown without a code change, covered by a test.** Added = through the API command and the editor
dialog; stored = saved and reloaded; queried = found by property path and unit-aware comparison from API, CLI and MCP;
shown = in the property dialog, a table column and a report, converted to the unit the view asks for.

Not in 2.6 (own items): format language (2.7), arrangements (2.8), catalog pages (2.9), override levels UI (2.14),
validation and protection enforcement (2.36), regions (2.37). 2.6 leaves the slots they need. There are no SQLite columns: the JSON files are the store
([0.18](../decisions.md#d-0-18)).

## Current state

- Definitions: `crates/openecraft-core/src/model/properties.rs` holds `PropDef` (key, name, class, group, type, unit as
  free text, choices, indices, default, description, `builtin`, `read_only`, `field`, `fallback`), `DataType`
  (Text, MultiLine, Integer, Real, Bool, Choice, Date, Link), `ObjectClass` (8 classes), `Library` and
  `Values = BTreeMap<String, String>`. The built-ins are a static table (`properties/builtin.rs`, `ROWS`) returned by
  `properties::builtin()`. The project keeps its own in `Project.property_db: Library` (`model.rs`).
- Key is the identity: `properties::def`, `valid_key`, `all_defs`, `define`, `undefine` (`properties.rs`), user keys
  checked by `check_user_key`. `undefine` strips values by key. There is no ID, so a rename is a delete.
- Values: text in `values` maps on project (`Project.properties`), device (`DeviceData`, via `prj.devices[tag]`), symbol
  (`SymbolInst.values`), cable (`Cable.values`). Addressed by `properties::Object` (Device(tag), Function(id), Cable(tag),
  ...), resolved in `values()` / `values_mut()`. Part properties are read-only, computed in `part_value`.
- Read order today (`properties::get`): PLC binding, part, computed, stored value, function definition default,
  `fallback` property, definition default. `origin()` reports where a value came from. Write: `properties::set` with
  `PropDef::check` (text normalisation only; `format()` appends the unit string, no conversion).
- Units are display text only (`PropDef.unit`, `format`). No unit groups, no SI factors. Other modules do their own
  unit parsing (`sizing.rs`, `formula.rs`, `parts.rs`).
- Consumers: API commands `crates/openecraft-api/src/builtin/properties.rs` (list/define/undefine/get/set, parameters
  by key), CLI `cli/src/tools/properties.rs`, tables `tables.rs` (`set_property`, `Table::columns`), `forms.rs`,
  `verify.rs`, `functions.rs`, `props.rs` (placed property texts and schemes), editor `openecraft/src/app/properties_ui.rs`
  and `properties_panel.rs`.
- Persistence: JSON project via `archive.rs` (`ARCHIVE_VERSION`, `convert()` upgrade steps, `Conversion`), split layout
  `storage.rs` (`LAYOUT`). Unknown fields are dropped on save (ADR 0005 context). Undo is snapshot comparison
  (`history.rs`, `History::track`), so every value in the `Project` is undoable for free.
- Tests live in `properties/tests.rs`, `props/tests.rs`, `tables/tests.rs`; samples in `sample/` are checked by
  `sample/tests.rs`.

## Target (summary)

See the architecture; only the shape that drives the steps:

1. `PropId` (permanent; today a u32 with a range per client, to become an ObjectId written `"client.counter"`, see
   [Later](#later-not-26-depends-on-3132)) plus name, displayed name, kinds, type,
   unit group, input, default, bounds, pattern, protection, override levels, deprecated.
2. `Schema` registry in core: built-in table + project/library definitions; lookup by ID, full name, short name.
3. `PropValue` typed (bool, int, decimal, text, date, datetime, multilingual text, quantity in SI, link), rows
   `(ObjectId, PropId) -> PropValue`; text API kept as a shim.
4. `units` module: groups (length, power, current, voltage, ...) with SI factors, parse "5.5 kW", format in a wanted unit.
5. Resolution chain of [properties.md](../../architecture/properties.md#property-definitions): own, device, region,
   symbol, part, page, project, default; result never stored.
6. Property path resolver (`device.part.rated_voltage`, short names, indices) used by queries and later by formats (2.7).
7. Unknown properties (IDs not in the registry) are kept on save.

## Strangler approach

Rule: the text API (`properties::get/set/display/keys_of`) and `Values` stay until the last step. The registry grows
under them; each step moves one consumer. Editor, CLI/MCP and website keep working because they call the same
functions. No step changes a stored value's meaning without an upgrade step in `archive::convert`.

## Steps (one pull request each)

### PR 1: `units` module (no dependencies, parallel from day one)
- New `crates/openecraft-core/src/units.rs` (+ `units/tests.rs`): `UnitGroup` enum/table (length, area, mass, time,
  frequency, current, voltage, power, apparent power, energy, resistance, temperature, pressure, flow, angle, ...), units
  with factor and offset (temperature), `parse(text, group) -> Result<f64 SI>`, `format(si, unit, decimals)`,
  `convert`. Table of units as data rows with `tr_const!` names, catalogs in all four languages.
- Reuse and fold nothing yet; list the ad-hoc parsers (`sizing.rs`, `formula.rs`, `parts.rs`) in the PR description as
  later clean-up (not in 2.6).
- Tests: round trips, kW/W/hp, degC/K offset, bad unit rejected, locale decimal comma.

### PR 2: `PropId` and extended `PropDef` (additive, file compatible)
- Needs 2.1 (ID allocator, client table). Add `id: PropId` to `PropDef` with `#[serde(default)]`; built-ins get fixed
  IDs from a reserved range assigned in `ROWS` (a test pins the table so IDs never change, like symbol keys); custom
  ones get a client-numbered ID when defined (`properties::define`).
- Add fields, all `serde(default, skip_serializing_if)`: `kinds: Vec<ObjectClass>` (derived from `class` while empty),
  `unit_group`, `display_name` / `description` translatable, `category` (= today's `Group`), `bounds`, `pattern`,
  `protection`, `override_levels`, `deprecated`, `inherit_from_region`. They are stored and shown only; 2.36 enforces
  bounds, pattern and protection, 2.14 the override levels. `DataType` gains `Decimal` alias handling, `DateTime`,
  `MultiText`, `Quantity` (variants added with `serde(other)`-safe reading; `Real` + `unit` keeps working).
- Old files: `convert()` step assigns IDs to user properties of `property_db` (deterministic order) and fills the
  name from the key. Bump not needed if it is folded into the format 3 step; otherwise see open question 1.
- Tests: ID stability of built-ins, IDs assigned on conversion, old library JSON still loads, `Library::merge`
  (`properties.rs:merge`) matches by ID first, then key.

### PR 3: `Schema` registry facade over the existing lookups
- `crates/openecraft-core/src/schema.rs` (+ tests; new row in `CORE_RULES` of `openecraft/src/conventions/tests.rs`
  and in docs/architecture.md): `Schema::of(&Project)` built from `builtin()` + `property_db`; `by_id`, `by_name`,
  `by_short_name(kind, short)`, `all(kind)`, rename keeps the ID. `properties::def/valid_key/all_defs` become thin
  wrappers over it (signature unchanged). Performance: build indexes once, cache in `OnceLock` for the built-in part,
  small per-project overlay, no allocation in `def()`.
- `undefine` and rename operate on the ID; values keep their ID so a rename touches one definition.
- Tests: lookup by all three routes, ambiguous short name returns an error naming both namespaces, rename keeps values
  (regression for today's delete-then-define).

### PR 4: Typed values and unit-aware read/write
- `PropValue` and `properties::get_value / set_value` next to the text API (`get` = `get_value(..).to_text()`,
  `set` parses text with `PropDef::check`, which delegates to the type). Quantity: parse "5.5 kW" via `units`, store SI
  f64; `display_in(unit)` for views. Text compatibility: built-in `Real` properties with today's `unit` string keep
  their stored text meaning (the stored unit of a built-in is its legacy unit) until an upgrade step converts them
  (open question 2). New custom properties with a `unit_group` are stored in SI.
- `PropDef::check` and `format` are rewritten on the type table; error texts are the existing translated ones.
- Tests: set "5,5 kW" read as 5500 W and shown "5.5 kW", wrong group ("5 m" on power) refused, bool/date/choice
  behave as before (existing `properties/tests.rs` unchanged and green).

### PR 5: Property rows (storage shape) behind the same API
- Add `PropRows` (`BTreeMap<(ObjectId, PropId), PropValue>` in memory; sorted vec for speed after bulk load) to the
  `Project`, serialised as `property_rows` in the project file next to the legacy maps. New writes by custom and unit
  properties go to the rows; built-in text values stay in `values` maps for now. `properties::values()` / `get` consult
  the rows first for rows-backed definitions. Object keys: `Object` (tag/id enum) resolves to the ObjectId of 2.1.
- Unknown rows (PropId not in the registry, including those of a newer file) are loaded into `PropRows` untouched and
  written back; this is the data-loss fix. A visible count appears in the project info (no editing).
- Upgrade step in `archive::convert` moves `property_db` custom values (key based) into rows, and removes them from the
  maps; a round trip test per step and a "newer file" test.
- Merge/collab: `collab.rs` and `storage/merge.rs` merge rows by (object, prop) key; extend their tests.
- Tests: write, save, reload, equal; undo/redo through `History` (snapshot compare includes rows); unknown row kept;
  deleting an object drops its rows; deleting a definition keeps rows hidden but warns (deprecated flow).

### PR 6: Resolution chain and `origin`
- Replace the ad-hoc order in `properties::get` with a chain of providers: own value, device, region (empty slot until
  2.37), symbol (function definition `defaults`), part, page, project, definition default (built as `CHAIN`). Mapping of today: `defaults` of the
  function definition = symbol level; `fallback` = device/part level where it already points there; keep `Origin`
  variants and add `Device`, `Part`, `Symbol`, `Page`. The result is never stored.
- Tests: table of every level present/absent; moving the order is not possible by data; a test that `get` with the
  full chain equals the old `get` for all built-ins on the demo and example projects (golden comparison, then deleted).

### PR 7: Property paths and queries
- `schema/path.rs`: parse and resolve `kind.name`, short names, `[index]`, `.part.` / `.device.` hops over the existing
  relations; returns `PropValue`. Same module is the base 2.7 builds on (the format language reads these paths).
- New command in `crates/openecraft-api/src/builtin/properties.rs` (table entry, `tr_const!` help): `query_property`
  (path, comparison with unit, kind) returning objects; extended `define_property` params (id/name/kinds/type/unit_group/
  bounds/pattern), `list_properties` shows id, kinds, unit group. Rename command `rename_property`. External protocol:
  additive only; update `docs/plugins.md` and `API_VERSION` only if a break appears (none expected).
- `cli/src/tools/properties.rs`: no change except help text; MCP and CLI take the commands from the registry.
- Tests: in `crates/openecraft-api/src/host/tests.rs` style through `Plugins`: define a custom property with unit group
  power, set on a device, query `> 5 kW`, expect the device; the roadmap done-when test lives here.

### PR 8: Editor, tables, reports, filters on the registry
- `properties_ui.rs` / `properties_panel.rs`: definition dialog edits the new fields; value editor takes a unit chooser
  for quantity properties; custom properties appear in the groups by `category`. All texts through `tr()` in four
  languages plus catalogs of the 16 others when possible; `cargo run -p openecraft-i18n --example tidy`.
- `tables.rs`: `Table::columns` adds a column per registry property of the table's kind (shown in the unit the view
  asks for); `forms.rs`, `verify.rs`, `search.rs` read through `Schema`. `props.rs` placed property texts keep keys,
  resolved through `by_name`.
- Website: demos run the same crates; add a demo project property (example project in `sample/` with one custom
  quantity property, `sample/tests.rs` extended) and the `website/src/texts.rs` entries if page text changes.
- Tests: a table with the custom column, a report line in a chosen unit, UI conventions test stays green.

### PR 9: Library files, macros and docs
- Export / import definitions as library items (`Library` JSON now; the per-item JSON file layout comes with 3.4):
  `Library::merge` by ID, a project setting `accept_properties_from_macros` (default ask) checked in `macros.rs` on
  insert; definitions travel with macros.
- Docs: `docs/plugins.md`, `docs/de|fr|es` translations of any changed document (tests compare), `CHANGELOG.md` entry,
  `docs/architecture.md` crate/module table.
- Tests: export/import round trip, macro carrying a definition respects the setting.

### Later (not 2.6, depends on 3.1/3.2)
Properties written as a JSON object per object, keyed by property ID, one object per line of the split files (item
3.25, [ADR 0015](../../adr/0015-json-project-store.md)); the `PropRows` sorted vec is the in-memory form, so the change
is storage only. Move built-in text values from `values` maps to rows by an
upgrade step once 3.2 lands; delete `Values` and the shim then. With it (amended 2026-12-03,
[ADR 0005](../../adr/0005-schema-registry.md#amendment-2026-12-03)): `PropId` becomes an ObjectId, written
`"client.counter"`; built-in properties keep fixed IDs of client 0, custom ones take IDs from the client's counter, and
an upgrade step maps the old `u32` IDs (`(client + 1) << 16` ranges) to them.

## Order and parallelism

- PR 1 (units) is independent: start immediately, also before 2.1.
- PR 2 needs 2.1 merged. PR 3 after 2. PR 4 after 1 and 3. PR 5 after 4. PR 6 after 5 (can overlap PR 7 once PR 4 is in).
- PR 7 needs 3 and 4 (path resolution on typed values) and can run beside 5 and 6 on a shared registry API.
- PR 8 needs 5 and 7. PR 9 after 8 (library) and can start the export part after 3.
- Other items: 2.7 (formats) starts on PR 7's path module; 2.14, 2.36, 2.37, 2.38 and 3.23 wait for PR 5 and 6;
  2.3 (typed operations) wraps `properties::set_value` as an operation, so keep the setter in one function.
- Phase 1: 1.2 (tracked changes) rewrites how `History::track` compares; rows must be a tracked collection, so agree
  its change interface before PR 5.

## Risks

- **Performance:** generic rows are slower than struct fields. Mitigate: built-ins stay in maps/fields; rows only for
  custom and unit properties; `Schema` lookups are O(1); benchmark in PR 5 against the budgets of speed.md (1,000 and
  5,000 pages, 1.1). Snapshot compare in `History` grows with rows until 1.2 lands.
- **File compatibility:** unknown fields today are dropped; rows and unknown rows must round-trip. Every format change
  is a `convert()` step with a test from a stored old file. Older apps reading new files lose rows; this is the
  existing "newer version" message path (`archive.rs`, `storage.rs` LAYOUT check). Do not change stored units of
  built-ins silently.
- **Merge conflicts:** `properties.rs`, `model.rs`, `tables.rs` and the i18n catalogs are hot. Keep PRs small and
  rebased daily, no formatting churn, catalogs only through the tidy tool. Phase-1 work touching `history.rs`, `tables.rs`
  and the editor property panes needs a heads-up; 2.1 changes `Object` identity, PR 2 depends on its final shape.
- **Scope creep:** unit parsers elsewhere and region/format features are tempting; stay out until their items.
- **Rename semantics:** names appear in saved placed property texts (`props.rs`, `PlacedProp.key`) and forms; they stay
  key based until 2.7 binds names to IDs. A rename in 2.6 must keep those working (alias table in `Schema`).

## Tests per step (summary)

PR 1 unit tests; PR 2 ID stability and conversion; PR 3 lookup and rename; PR 4 quantity round trips; PR 5 file round
trip, unknown rows, undo, merge, collab; PR 6 golden equality of old and new resolution; PR 7 the roadmap done-when
test through `Plugins`; PR 8 table/report/UI convention tests, sample test; PR 9 import/export and macro setting. Every
PR: `cargo test --workspace`, clippy for desktop and wasm targets (AGENTS.md); unit tests only in `tests.rs` files.

## Open questions for the maintainer

1. File format: fold the `property_rows` and property ID upgrade into format 3 of 2.1 (if it is unreleased), or a
   format 4 step? One bump is cheaper for users.
2. Stored unit of existing built-in properties (`Real` with `unit` such as kW): keep their legacy stored unit until an
   upgrade step after 3.2, or convert to SI at once in the format step? The plan keeps the legacy unit (no value changes).
3. Built-in property IDs: reserve a fixed range (for example below 100,000, client-independent) in `ROWS`? The plan
   assumes yes, so every client has the same ID for `device.rated_voltage`. Decided 2026-12-03: fixed IDs of client 0
   ([ADR 0005](../../adr/0005-schema-registry.md#amendment-2026-12-03)).
4. Done-when says "stored, queried": is storage in the JSON project file plus the in-memory row table acceptable for
   2.6? Decided by [0.18](../decisions.md#d-0-18): the JSON files are the store, there are no typed columns.
5. Short names and EPLAN numbers: the current keys (`device.rated_voltage`) are already dotted. Keep them as the
   full names of built-ins, or rename to the `core.` namespace of the ADR (`core.device.rated_voltage`) with an alias
   table for old files, keys and placed texts?
