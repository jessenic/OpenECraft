# IDs and names

The hidden IDs of objects inside a project, the identifiers and structured item numbers of library items, and the numbering schemes.

The records these IDs name (functions, placements, connection points, lines, PLC cards and so on) are in [domain-model.md](domain-model.md).

## IDs

Objects inside a project and items that travel between projects get different kinds of ID.

**Objects inside a project** (devices, functions, pages, connections and so on) have a 64-bit integer ID:

```text
ID = client × 2⁴⁷ + counter      (16-bit client number in the high bits, 47-bit counter)
```

- **Written form:** in the project's files an ID is the string `"client.counter"`, always with both parts: `"0.17"`
  is object 17 of client 0, `"3.17"` object 17 of client 3. In memory it is the 64-bit number. The string is readable,
  safe in JavaScript (which loses precision above 2⁵³) and as fast to read as a number (measured,
  [plan 3.25](../roadmap/plans/3-25-readable-files.md#4-references-and-names)).
- **The counter starts at 0 for every client** and counts up, so IDs stay short: client 12 makes `"12.0"`,
  `"12.1"`, `"12.2"` … A kind whose records are grouped in files takes aligned blocks of 16 (its group size) from the
  same counter (kind blocks, [plan 3.25](../roadmap/plans/3-25-readable-files.md#grouping-key-open)). The counter and
  the open block of each kind are kept per computer, project and client in the user's settings folder, so a new
  editing session or a run of the command line continues them instead of starting new blocks.
- **A new project** made on a computer gets that computer's client number like any working copy (below); a project
  from before 3.28 keeps client 0, registered in `data/clients/0.json`.
- **Why the client number comes first:** the IDs of each client form one continuous range, so new objects always
  come at the end of their range, records of one client are grouped in their own files and the order of the files
  stays stable.
- **Working copies without a server** (git clones, copies on a share): each computer picks a random unused client
  number, one of the 65,536 the 16-bit client number allows, and records it in `data/clients/<n>.json`, mapped to a
  random computer ID in the user's settings folder, so a reclone on the same computer reuses it
  ([ADR 0001](../adr/0001-object-ids.md), item [3.28](../roadmap/phase-3-project-file.md#3-28)).
- **A clash** (two working copies picked the same number before either pushed) is found when a pull or merge brings
  in a `data/clients/<n>.json` with another computer ID. Before merging, the editor, `openecraft-cli` or the merge
  driver gives the local copy a new client number and renumbers its objects that were not pushed yet, with every
  reference to them, and then merges. Pushed objects are never renumbered.
- **Server:** each user, device, agent or branch that joins a project gets the lowest unused client number of the
  project's client table and keeps it. It can then create objects offline without ever colliding with another
  client. This replaces today's project server, which reserves a block of 1,000,000 counters per session.
- **The client table** records who each client is, so every ID shows who created the object. The rename and audit
  logs use this.

**Items that travel between projects** (symbols, macros, plot frames, forms, parts, property definitions and so on)
have two identifiers:

| Identifier | Example | Rules |
| --- | --- | --- |
| Hidden ID | UUIDv7 | Identifies this exact item and its history, unique worldwide without coordination. Used for hashes, revisions and updates |
| Item number | `1.10.20.10.2.0.1.A` | Structured (below), set by the user and kept the same across libraries: the normally open contact has the same number in the IEC library, in the NFPA library and in every customer's standard. Unique within its kind and library |

**Structured item numbers.** An item number is not a running count. It is a text of segments joined by dots, which
place the item in a tree, so related items sit together and a new item's number follows from where it belongs.

**Function definitions are library items too,** numbered down to the definition level; a symbol's number is the
number of its default definition followed by the symbol and its variant. Definitions describe logic, not drawings,
so they are the same for every standard and live in the General standard ([Standards](standards.md#standards)); a company can add
definitions of its own.

**The default scheme for symbols** follows the levels of EPLAN's function definitions (trade, area, category, group
and definition, [structure.md](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/structure.md#1-function-definition-levels)), with one more level for the number of connection points. The reference lists EPLAN's trades and categories and maps each
category to an area here. The names and numbers of OpenECraft's tree are its own. Below the definition come the
symbol and its variant:

| Segment | Example | Meaning |
| --- | --- | --- |
| Trade | `1` | Electrical engineering |
| Area | `10` | Coils and contacts |
| Category | `20` | Normally open contacts |
| Group | `10` | Normally open contacts: the basic function |
| Points | `2` | The number of connection points; `n` for definitions that take any number |
| Definition | `0` | The general definition; exact ones follow, such as `10` for a power contact and `20` for an auxiliary contact |
| Symbol | `1` | The drawing of this definition; further drawings of the same function get further numbers |
| Variant | `A` | A drawn orientation (A to H, [E-05-017](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/05-symbols.md)); symbols can also be rotated and mirrored freely |

The general normally open contact with two connection points is then `1.10.20.10.2.0.1.A`, and the power contact
`1.10.20.10.2.10.1.A`.

| Trade | Areas, for example |
| --- | --- |
| `1` Electrical engineering | Coils and contacts; switches and push buttons; protective devices; motors and drives; signal devices; measuring devices; power supply and converters; passive components; semiconductors; sensors; terminals; plugs; PLC; cables and connections; potentials and interruption points; black boxes and device boxes; single-line; building installation |
| `2` Fluid power | Hydraulics; pneumatics; cooling and lubrication |
| `3` Process engineering | P&ID equipment, valves, instruments and lines |
| `4` Mechanics and panel layout | Enclosures, rails, ducts, busbars, mounting parts |
| `9` General | Graphics, frames, symbols without a function |

What each level does:

- **Trade, area and category** sort the tree and decide the behaviour of the function: a contact is evaluated as a
  contact, a terminal as a terminal.
- **The points level fixes the connection points.** A symbol always has a fixed number of connection points; only a
  function definition can be variable.
  - Under a number such as `2`, every definition and symbol has two connection points, so switching standards is
    safe: items with the same number connect the same way.
  - Under `n` (for black boxes, device boxes, PLC cards, plugs and multi-pole devices; [connection points](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/structure.md#6-connection-points)), one definition
    serves symbols with 2, 3 or more connection points, optionally within a minimum and maximum.
  - On a switch of standard, connection points are matched by their designations. A point the new symbol does not
    have is kept with the old symbol and reported.
- **General and exact definitions.** The general definition (`0`) stands for any function of its group, for a project
  whose parts are not chosen yet; on device selection it matches every exact definition of the same group. Parts use
  exact definitions only.
- **The definition carries the function data:** identifying letter, default properties, connection point
  designations and the property arrangement.

**Default schemes of other kinds**

| Kind | Default scheme |
| --- | --- |
| Function definitions | Trade, area, category, group, points and definition: `1.10.20.10.2.10` |
| Parts | The product groups of `openecraft-parts`, which follow EPLAN's product group numbering ([E-13-017](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md)), then the part number |
| Plot frames | Paper size, orientation, frame number: `A3.landscape.1` |
| Forms | Report kind, form number: `terminal_diagram.2` |
| Property definitions | Their dotted names: `core.device.rated_voltage` |
| Report definitions, replacement tables, schemes, rule sets, dictionaries, layers, workspaces | Kind, then a name or number: `scheme.numbering.2` |

Every kind of library item in OpenECraft's library (section [Storage](storage.md#storage); EPLAN's master data: [structure.md](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/structure.md#9-master-data)) has an
item number in this form, so the scheme is general enough for all of them; only the default segments differ. Macros
are the one exception: they are named, not numbered (below).

- **No limits:** a number can have any number of segments, and a segment any number of digits or letters. There is
  always room for another item, group or level.
- **Sorted by segment:** segments compare as numbers where they are numbers, so `1.20.9` comes before `1.20.10`.
  Numbers are given in steps of 10, so a new item fits between two existing ones; where there is no gap, a further
  segment does (`1.10.20.10.15.1`).
- **No cost in speed:** item numbers are never record keys. Placed objects refer to the hidden ID of the project's
  library key record, and numbers are compared only when an item is resolved, for example on opening or when the
  standard is switched.
- **Schemes describe, they do not limit:** a numbering scheme per kind (symbols, macros, plot frames, forms, parts
  …) is a library item that names the segments, translates those names and suggests the steps. A company can add a
  segment, such as a sub-group, without a change to the software. OpenECraft ships a default scheme for every kind.
- **Sort order apart from the number.** Every item and every node of the tree has a sort key (section
  [Manual order](object-model.md#manual-order)). Dragging an item or a whole group to another place in the Insert center or a library
  changes only its sort key, never its number, so a tree that was not planned ahead can still be put in the right
  order. Without a sort key, items sort by number.
