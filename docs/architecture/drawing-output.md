# Drawing output

How revisions are marked on drawings and how layers and plot styles colour the output.

## Revision marking

Every change since a revision is known exactly, per object and per property, by comparing the project with the
snapshot of that revision, which clean-up of the history always keeps. Revised content therefore never has to be
marked by hand; a **revision style** says what happens to it.

**A revision style** is a library item of a standard, so a company or a client sets it once. It has one rule per kind
of change, and the rules can differ per kind of object:

| Kind of change | What a rule can do |
| --- | --- |
| Added objects | Colour, line type, line weight, layer, plot style; a cloud around them; a revision marker (a triangle with the revision index) beside them |
| Changed objects | The same, for the whole object or only for the changed property texts |
| Deleted objects | Show them as outlines where they were, struck through, or not at all |
| Moved objects | Treat as changed, or ignore when only the position changed |
| Changed pages | A marker in the title block or the page margin, an entry in the revision overview |

- **Per kind of object:** a rule can apply to all objects or only to some kinds, such as connections, device tags or
  property texts, so a style can, for example, colour changed wires red, cloud changed devices and only mark pages
  whose plot frame changed.
- **Against which revision** is chosen per output: the last released revision by default, or any other.
- It applies to the screen, PDF, print and DXF alike, because it is drawn through the `Draw` trait, and a plot style
  can keep the revision colours when everything else is printed black.
- Releasing a revision starts the marking anew; the revision overview and the title block list the revisions as
  today.

## Layers and plot styles

A layer manager as in AutoCAD decides how objects look, and plot styles decide how they come out on paper:

- **Layers** have a colour, line type, line weight, text style, transparency and plot style, and can be visible,
  printed or locked. Every object takes its look from its layer unless it sets its own.
- **A default layer per kind** ([E-02-099](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/02-pages.md)): symbol graphics, connections, each kind of property text, cross
  references, plot frames and so on each have one, so all projects of a company look the same. Layers are library
  items of a standard.
- **Plot style tables** are library items of two kinds: colour-dependent tables (like AutoCAD's CTB), which map
  each colour to the colour, grey level and line weight on output, and named tables (like STB), whose styles are
  assigned to layers or objects.
- **Colour, grey or black and white per output:** a table chooses what keeps its colour and what does not, for
  example everything black except the revision marking and the safety circuits, or everything grey except the new
  work.
- AutoCAD `.ctb` and `.stb` files can be imported. The screen can preview the plot style, and PDF, print and DXF
  use it.
