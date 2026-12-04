# Windows

How pages, panes and projects open in windows of their own, and how workspaces remember each monitor setup.

The editor works like a PDF editor with several documents and windows: any page or pane can be dragged out into a
window of its own, and every window has the whole toolset. All windows belong to one running app with one engine, so
they act as one program.

- **Pages in their own windows.** A page tab dragged out of the main window opens in a new window, on any monitor;
  dragged onto another window it joins that one. Several pages can be open side by side, also several views of the
  same page.
- **Full toolset in every window.** Each window has the ribbon, the quick access row, the status bar, its own panes
  and the command search, and every command and key works there. Panes already open in windows of their own (#268);
  pages and the full ribbon follow.
- **Any ribbon works on any page.** A ribbon does not belong only to the pages of its own window:
  - Commands on the selection (rotate, delete, properties, align) act on the shared selection, wherever it is.
  - A tool chosen in any ribbon (insert symbol, draw a wire, measure) applies where the user clicks next, also on a
    page in another window.
  - Page commands (page properties, renumber, print) act on the active page: the page last clicked in, marked by
    its frame in every window.
  - Project commands (checks, reports, exports) act on the project of the active page.
- **Several projects at once.** The app can hold several open projects. Each window shows which project it belongs
  to; panes such as the navigators follow the project of the window in front.
- **One engine, one state.** Every window reads the same in-memory model. An edit in one window appears in all of them
  in the next frame; undo, history, checks and block properties are per project, not per window.
- **Drag and drop between windows.** Symbols, devices, macros and parts drag from a pane or page in one window onto a
  page in another. Pages and objects dragged between two projects are copied with new IDs and take on the target
  project's standard (section [IDs](ids-and-names.md#ids)).

**Workspaces per monitor setup.** People move between desks with different monitors, so a workspace remembers where
everything goes for one monitor setup:

- **What a workspace remembers:** the monitors it was made for (count, arrangement, resolution, scale, model) and the place and size of every window, pane and dialog on them. A moved dialog is kept at once, without a save command.
- **Switching with the desk.** At start or when the monitors change, the app switches to the workspace saved for them, or asks first. Places are stored relative to their monitor, so a window whose monitor is missing moves to the nearest one. Each workspace is a JSON file in the user's settings folder.