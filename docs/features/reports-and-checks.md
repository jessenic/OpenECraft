# Reports, forms and the project check

Reports as windows, CSV / Excel or live report pages, title blocks and report forms (also graphical and own drawn forms), and the project check with its message management.

## Reports

Table of contents, device list, bill of materials (with parts and prices),
terminal diagram, connection list, PLC assignment list, potential overview, cable
overview, cable diagram — in a window,
as CSV export, or inserted as live report pages.

The filter of the *Reports* pane finds a report by its title, its name or the
standards it follows, ignoring case, spaces and dashes: `VDE 0100 600`, `0100-600` or
`IEC 60364-6` find the three inspection and test reports, `ISO 13849` the safety
functions, `60909` the short circuit report (`list_reports` with `search` on the
command line).

The device list and the panel legend show the manufacturer, type number and order
number of the parts assigned to a device (columns *Manufacturer*, *Type number*,
*Order number*, shown when a listed part has a value). A device with several parts
has one row per part: its own values in the first row, the device tag in every row,
so that filters and sorting keep the parts with their device; a report form with
*Leave repeated values of the first column blank* shows the tag only once.

**Structure overview, cable and duct totals**: *Structure overview* lists every
identifier of the structure management and every code of the page aspects (`=POWER`,
`+CAB1`, `&EFS` …) with its description and the number of pages and devices using it,
the levels of the page tree first: the legend at the front of the documentation.
*Cable totals per type* sums the cable lengths per part (cables without a part per
type, cores and cross-section) with a total row; cables without a length add `+ ?`.
*Duct and rail totals (stock bars)* sums the cut lengths of the wiring ducts and
mounting rails of all enclosures per part and gives the bars to order: of the length
in the part's data `Stock length: 2000 mm`, else of the length of a part sold by the
piece, else of the panel rule *Stock length*; the pieces are cut from the bars longest
first, a piece longer than a bar takes whole bars. The busbar systems are listed too
with the panel rule *Busbar systems in the duct and rail totals*
(`panel_rules --busbars_in_totals true`). Report forms filter them by any
column, e.g. one aspect (`report --kind structure_overview`, `cable_totals`,
`ducts_rails_totals` on the command line).

Cable sold by metre needs a positive length for its material quantity. A missing
length is shown as `?`; if other cables of that article have lengths, the row
shows the known quantity plus `?`. Prices and the report sum also indicate the
unknown portion. The cable check names each metered cable needing a length.
Cable counted by piece keeps its one-piece quantity when no length is supplied.

Cable parts may supply `Outer diameter: 6.3 mm` in their technical data. Selecting
the part applies this dimension to routing; a part without a valid dimension
returns to the estimate from its cores and section. `apply_cable_part` exposes the
same catalog operation through the shared command registry.
The cable picker includes project-local parts as well as the configured catalog;
local metadata and classifications take precedence for repeated article numbers.
`list_cable_parts` exposes the project and built-in choices to plugins and CLI/MCP.

**Distribution board overview** (report *Distribution board overview*,
`board_overview`): board by board – the cabinet a device is placed in, else the
location of its tag (`+UV1`) – every protective device fed from the mains, every
residual current and surge protective device and the main switches and switches on
the mains of the board, as a tree: every device below the one it is fed from in the
same board (the circuit breakers below their residual current device), in the order of
the schematic, so that it shows what switching off a residual current device cuts off;
on a page drawn with lines from branch to branch, the tags right after the lines. A device not placed in a cabinet belongs to the
board of the devices of the same function and location that are.
Each row has the kind (circuit breaker, fuse, motor protection switch, RCBO for a
breaker with a residual current function, arc fault detection device by the tech data
`Arc fault detection: yes` of its part (e.g. `GEN.AFDD-MCB-1PN-B16`, a circuit breaker
with arc fault detection; `no` overrides the description) or, for parts without it,
`AFDD` / `arc fault` in the description or tech data, residual current device, surge protective device, main switch, switch),
the type (`B 16 A`, `40 A RCD 30 mA`, the *Surge protection type*), the phases, the
residual current device protecting it, the function text (*Spare* when nothing is
connected behind it; without one what it feeds: `Socket outlet: -XD1 – -XD5`), the rooms
of its circuit, the cables leaving the board with their type and where it is drawn (a
click in the *Reports* pane jumps there). In the device properties (tab *Device*)
*Distribution board overview* shows any other device the user operates in a board
(e.g. a staircase timer) with *Show* and leaves one out with *Hide*; with *Automatic*
the part decides: its tech data `Distribution board overview: Show` or `Hide`, else its
functions (protective, residual current and surge protective devices, switches on the
mains of a board).

**Report pages** (*Page properties* of a report page, `set_report_page`): the groups
shown – boards, strips, cables … of the first column, ticked one by one or as a pattern
(`+UV1`, `-X*`) –, the columns shown (a tick per column), the aspects of the device
tags (*Tags shown as*: full tag, location and device …), the tree of a report that has
one (*As a tree*) and the graphical form or the table; these settings are the page's own, also on the pages
of a report block. *Form* comes first: with the graphic only the columns it can leave
out are offered (in the terminal diagram the potential, the function text and the
location), and hidden ones are left out of the graphic too. Texts too long for their column are wrapped (up to three lines).
*Continue on following pages* (`continue_report_page`) adds pages after the page for
the rows that do not fit and removes them again when the rows shrink (the page becomes
a report block that follows the project); *Every group on pages of its own* gives
every board or strip its own pages, switched on and off again in the page properties of
any of its pages (`set_report_page per_group= follow=`). Such a block is updated after
every change; other report blocks with *Follows the project* too. Its pages stay where
they are when they are moved (e.g. the page of a board into the section of its floor);
new pages come after the page before them.

## Forms

Title blocks are lists of lines, rectangles, texts with placeholders
(`{project}`, `{page}`, `{sheet}`, `{page.previous}` / `{page.next}`, `{rev.date}`,
revision tables with `{rev.1.name}`, `{rev.2.name}` …, user properties `{prop:Name}` …)
and images, edited in the title block editor and shared as files; one per project with an
override per page (built-in: Standard, Compact, None). Texts can be bold, italic and
rotated (e.g. 90° for texts running upwards). An image element keeps its own picture
(PNG, JPEG, e.g. the company logo, travelling with the title block file) or shows the
project logo of *Project properties › Logo* (e.g. the customer's, different in every
project), fitted into its rectangle with its aspect ratio; the cover page shows the
project logo above the project name or at a place of its own (*Project properties ›
Logo on the cover page*, `set_cover_logo`). Drawn report forms take the same elements.
In both editors a selected element shows grips: rectangles and images are resized at
their corners and edge middles, QR codes at their corners (they stay square), lines at
their ends; a round handle turns lines and texts in steps of 15° (1° with Alt held), and
the properties take the width and height of rectangles and images and the length of lines.
Every element can be limited to pages of some types (e.g. a field only on report
pages) or to a filled placeholder (e.g. the second row of a revision table only with
`{rev.2.name}`); lines, rectangles and texts get their own colour, lines and rectangles
dashes. **QR codes** encode a text with placeholders (e.g. a link to the project in the
document management with `{project}` and `{page}`). The title block of a page is its
own, else the one of its page type (*Title block by page type*), of its plot frame
(e.g. a narrower one for A4 portrait), the project default. `{rev.status}`,
`{rev.approved_by}` and `{rev.approved_date}` show the state of the revision workflow
and who approved the last revision.
**Stamp**: a large text across every page that follows the revision workflow, e.g.
DRAFT while a revision is prepared, FOR APPROVAL in review, nothing (or AS BUILT) when
released (*Forms › Title blocks › Stamp*, `set_stamp`).
**Company library**: the project's own title blocks, report schemes and plot frames are
published to the parts server and loaded into other projects (*Title blocks › Company
library*, `parts_company_forms` (`publish`); publishing needs the
right to edit catalogs). Report forms choose the columns, their order, the heading and
the rows per report page, the alignment of each column, columns summed in a total row
below the last row (with the unit of their values) and shaded every second row.
**Graphical forms**: a report form of the terminal, cable or plug diagram or the PLC
assignment can switch to its graphical form – the strip drawn with a box per terminal (levels marked), end
brackets and end plates, jumper bridges and the external and internal targets with
potential, function text and linked location; or each cable as a band with its cores
from end to end (potential, wire number, reserve cores dashed); the plug diagram as
a housing with socket and pin half per pin; the PLC assignment as a module per card
with the inputs coming in from the left and the outputs going out to the right.
**Drawn forms**: any report (also those of plugins) can be drawn with an own form –
graphics drawn once per page and a row drawing repeated for every row, downwards for
lists or sideways (e.g. one terminal beside the other); its texts take the columns as
placeholders (`{Device tag}`, `{Part number}` …), `{report}` and the title block
placeholders. The form editor (*Report forms › Own drawn form*) starts from the
report's table and shows the page with its real rows while lines, rectangles and
texts are added and dragged.

![The graphical form of the terminal diagram with end brackets, end plates and the targets of every terminal](../images/terminal-diagram.png)

## Project check

Aux functions without main function, duplicate main functions,
open connection points, unpaired interruption points, short circuits between
potentials, duplicate terminal numbers / PLC addresses, devices without part, more wires
at a connection point than its clamp takes or wires too thin or too thick for it (check
*Wires at connection points*, by the connection point data of the parts, e.g. from EDZ
files).
**Message management** (in the spirit of EPLAN's check schemes): every message has
a code per kind (`wires.3f9a1c`, the same in every language) and a fingerprint per
occurrence. Right click a message in the Messages pane to accept it as checked (hidden
and not counted until it changes), to change the level of its kind (error, warning,
note, off) or to switch its check off; the settings (⚙) list the checks, changed
levels and accepted messages (with note, user, date and whether they are still
reported). The tab filters by level, page and text and exports the messages as CSV.
The settings are stored with the project; the checks switched off and the changed
levels are exchanged as a **check scheme** file (JSON) between projects. Commands:
`list_checks`, `check_settings`, `set_check`, `set_message_level`, `accept_message`;
tools `export_check_scheme`, `import_check_scheme`; `check` shows codes and
fingerprints.
