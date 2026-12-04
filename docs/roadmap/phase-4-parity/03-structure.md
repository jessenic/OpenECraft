# F03 Structure identifiers

The area covers how a plant names the place of a page or device: the project structure and its identifier blocks, structure identifier management, structure boxes, reference identification (EN 81346, EN 61355-1) and the adoption of tags. The reference rows are in [eplan-reference/03-structure.md](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/03-structure.md); most of the area is built, so the items below close what is left.

Back to [phase 4](README.md).

| # | Item | Needs | Size | Rows | Done when |
| --- | --- | --- | --- | --- | --- |
| <a id="f03-1"></a>F03.1 | Project structure schemes: a scheme for pages and one per device type (general devices, terminal strips, cables, device boxes), each block identifying, describing or not available with an order, empty identifiers kept visible, narrowing refused when names would collide | 2.2, 2.3, 2.19, 2.21, 4.6 | L | E-03-001, E-03-004, E-03-005, E-03-011, E-03-026 | Project properties choose a scheme for pages and for each device type; narrowing a block that would give two pages one full name is refused with at most 10 of the pages listed; describing blocks keep their value without making names unique; the change is one undoable operation |
| <a id="f03-2"></a>F03.2 | Reference identification: switch to the EN 81346 aspects (function, location, product), `>` restarts a structure at its block, one row per product aspect in the full tag dialog, the object identifier of a page (product, function, location or free text) with its syntax check, and the NFPA, NEC and GOST differences as standards | 2.2, 3.6, 4.6, 2.19 | M | E-03-002, E-03-015, E-03-017 | A project with the switch on structures devices by product; `-K01.Q01&EFS/1` and `-K01.Q02&EFS/1` are two pages; free text is accepted and not syntax checked; a project in the NFPA standard writes its tags as that standard does |
| <a id="f03-3"></a>F03.3 | Structure box as an object: descriptive properties (function and engraving text, supplementary fields, technical data), main placement with cross references between boxes of one tag, the nesting setting with chained sub-identifiers and keeping a nested tag on a move, the full dialog with displayed and full tag, fill flag | 2.37, 2.6, 2.4, 2.19 | M | E-03-019, E-03-020, E-03-022, E-03-024, E-03-025, E-03-052, E-03-053 | Boxes of the same tag with one main placement show cross references and jump to it; with nesting on, a fuse in three nested boxes gets `=A2.A3.A4+O2.O3.O4-F3`, off it gets `=A4+O4-F3`; the identifier tab shows displayed and full tag |
| <a id="f03-4"></a>F03.4 | Bulk work in structure identifier management: original designation and a description per language with a supplementary field, paste of rows from a spreadsheet, upper-case conversion, rename with a choice for sub-identifiers and from a navigator node, merge refused when pages would collide, find and replace, a syntax check with its scope, sort criteria | 2.2, 2.3, 2.15, 2.35, 2.36 | M | E-03-028, E-03-030, E-03-033, E-03-034, E-03-035, E-03-037, E-03-039, E-03-044, E-03-055 | Renaming A1 to A3 asks whether A1.1 and A1.2 follow; a merge that would give two pages one name is cancelled with a message; replace in a column changes designation and description only; an illegal character found by replace opens the syntax dialog |
| <a id="f03-5"></a>F03.5 | Views on identifiers: navigator tree levels per project (hide, add a property as a level, reorder) for every navigator, a choice dialog with filters, results of a usage check added to the search results, descriptions imported from pre-planning, the user setting for the order of new identifiers | 2.41, 2.4, 2.15, 2.28 | M | E-03-013, E-03-031, E-03-040, E-03-042, E-03-043 | A project hides the installation-site level of the page navigator and adds the page type as a level; marked identifiers add their objects to the search results; pre-planning descriptions overwrite the existing ones and a description that is not unique is refused with a message |
| <a id="f03-6"></a>F03.6 | Moving structures between projects: copy of pages and devices into a project with another structure (describing keeps a block, not available drops it, devices keep the displayed tag and adopt only identifying blocks that exist), and export and import of a project's structure as a file | 2.2, 2.25, 3.4, 3.22 | S | E-03-014, E-03-057 | A page copied into a smaller structure keeps a describing block and loses a not available one; the structure written from one project and read into another gives the same schemes, separators and identifiers |

## Rows covered by existing items

These rows have a missing part that an existing item builds; no new item.

| Rows | Item |
| --- | --- |
| E-03-006, E-03-008, E-03-009, E-03-010 | [4.6](README.md#4-6): functional assignment, higher-level function number and user-defined blocks, changeable prefixes and separators, `\` and `?` as reserved characters |
| E-03-007 | [2.2](../phase-2-object-model.md#2-2): identifiers stored as parts, levels per block |
| E-03-021, E-03-023, E-03-047, E-03-048 | [2.37](../phase-2-object-model.md#2-37): regions with a polygon, box scale, adoption of names from the left or above, nesting and removal of repeated tag parts as a format over the containing chain |
| E-03-032, E-03-058 | [2.15](../phase-2-object-model.md#2-15): stored manual order of identifiers |
| E-03-041, E-03-054 | [4.11](README.md#4-11) and [2.2](../phase-2-object-model.md#2-2): change protection per identifier, parent, level and sort key |
| E-03-051, E-03-056 | [2.4](../phase-2-object-model.md#2-4): dependency order of boxes and devices as a query |

Rows left out on purpose: none.
