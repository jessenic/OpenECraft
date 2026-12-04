# Object model

How objects are identified and named, how devices and main functions work, and how manual order is kept.

**In short:** people work with names such as the device tag ([EPLAN's naming](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/04-devices.md), [E-04-020](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/04-devices.md)). Below the names, every
object gets a hidden ID as an extra layer for the software.

This applies to every named object: device, function, page, cable, strip, PLC card, symbol, form, part, property,
layer and so on.

The kinds built on this platform (functions and placements, terminals and strips, lines, PLC, planning objects, regions, page kinds) are in [domain-model.md](domain-model.md).

| Field | Example | Rules |
| --- | --- | --- |
| ID | `5231` | Hidden and permanent; all references point to it. Made of a client number and a counter, so two offline computers never create the same ID (section [IDs](ids-and-names.md#ids)) |
| Name | `-K1` | The readable identity, such as the device tag. Editable. Duplicates are not blocked: functions with the same device tag belong to the same device ([E-04-048](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/04-devices.md)) |

**Names** ([E-03-034](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/03-structure.md), [E-04-047](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/04-devices.md)):

- Entering a device tag that already exists adds the function to that device.
- Renaming one function to another device's tag moves the function to that device.
- Renaming a device renames all its functions.
- The project check reports real conflicts, such as two main functions of one device.

**Main functions** ([E-04-036](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/04-devices.md)). A device has exactly one main function, which carries its part and its device data, and the main
function must be placed:

- **Any representation that places the function itself** can hold it: multi-line, single-line, fluid, P&I diagram,
  functional diagram, topology, 2D panel layout and the 3D layout space. Overview and pair cross-reference symbols
  cannot, because they only repeat a function placed elsewhere, and graphics have no function.
- **3D placements are functions.** A part placed in the layout space is a function of its device, like a symbol on a
  page, so a device drawn only in the cabinet is complete, and a cabinet copied between projects brings its devices
  with their main functions.
- **Checked:** the project check reports a device whose main function is not placed.
- **Moving the role** to another function of the device is one operation, so a project never has to be redrawn
  because the wrong function was main.
- **Shown in the device navigator** with where it is placed: on which page, or in which enclosure.

**Symbol and function definition are separate** ([function definitions](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/structure.md#1-function-definition-levels)). A symbol brings a default function definition, but a
placed function can carry another one, for example a normally open contact drawn with the general symbol but defined
as a power contact. The new definition must fit the symbol: the same category and the same number of connection
points, or a definition that takes any number. Changing the definition keeps the drawing; changing the symbol keeps
the definition.

**Devices with the same tag are one device.** When two devices end up with the same tag, through a rename, a paste
or edits made offline by two people, they are merged into one device ([E-03-034](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/03-structure.md)). The merge is an operation
of its own, so it is logged and can be undone, and the project check reports what does not fit, such as two main
functions. Two devices that only a git merge gave the same tag are never merged automatically: the merge analysis
([3.31](../roadmap/phase-3-project-file.md#3-31)) reports them and gives the automatic tag of the incoming side again
([operations.md](operations.md#allocation)).

**What the IDs add.**

- **Co-authoring:** edits point to IDs, not names. One user can rename `-K1` while another edits its properties, and
  neither edit is lost.
- **Rename log:** every rename is an operation with its old and new name, its author and its time.

Each view chooses how to show the name: the full tag `=A1+CAB1-K1` or the short tag `-K1`.


## Manual order

Wherever people put things in an order of their own, the order is a hidden **sort key**, not a number they have to
plan ahead. Terminals and the function templates of a part keep an order of their own in EPLAN ([E-08-037](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/08-terminals-plugs.md), [E-08-032](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/08-terminals-plugs.md)); sort keys
do the same everywhere, without renumbering:

- library trees and the Insert center; terminals in a strip; pins of a plug; cores of a cable; channels of a PLC card;
  the function templates of a part, which decide how its functions are assigned on device selection;
  structure identifiers in the structure management; pages beside their page numbers; layers; property categories and
  properties in dialogs; columns of reports and tables; workspaces and favourites.
- **How it works:** a sort key is a short text that sorts between its neighbours, so moving one item gives it a key
  between the two it was dropped between and changes nothing else. Keys are rebalanced in the background when they
  grow long.
- **Under the hood:** the user only drags and drops; the sort key is an ordinary property and every move is an
  operation, so it is undone, logged and shared like any other edit. Two people moving different items never
  conflict.
- **Automatic orders stay automatic:** where an order follows from the data, such as terminals sorted by number or by
  target, it is a sort rule, and a manual order replaces the rule only where the user asks for it.
