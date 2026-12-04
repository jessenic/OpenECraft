// The video "conveyor": a walk through the fourth example project (the demo project):
// its schematic pages, the control cabinet in 3D, and the PLC that runs its program
// in the simulation. Its steps, for record.mjs; its texts are conveyor.json. Nothing
// is drawn: the example is opened from the start page.
import { FIT, SIM, near, walk, TAB_Y, SIMULATION_TAB, RESET, SCHEMATIC, PANEL, SIMULATE, CONTROL_PANE, PROGRAM_PANE, REPORT, ORANGE } from "./walk.mjs";

// The pages of the navigator: in the Schematic workspace, and the narrower one of the
// Simulation workspace.
const PAGE = { 2: [100, 278], 3: [100, 312], 4: [100, 338], 5: [100, 364], 6: [100, 390], 7: [100, 416], 8: [100, 442] };
const LIVE_PAGE = { 3: [70, 320], 4: [95, 354] };
// The views: the circuits of the schematic pages, the drawings of the mounting layout,
// the circuit in the simulation.
const [CIRCUIT, DRAWINGS, LIVE] = [[452, 285], [615, 410], [517, 277]];
// The Panel layout workspace: the menu of its Messages pane with Close, the View menu
// of its ribbon with the 3D view, and the middle of its view.
const [MESSAGES, CLOSE, VIEW_MENU, VIEW_3D, CABINET] = [[1000, 598], [1034, 649], [858, 75], [862, 137], [620, 420]];

// Before the camera starts: no Messages pane in the Panel layout workspace either.
export async function prepare(api) {
    const { tap, workspace, setup } = walk(api);
    const { sleep, move, shot, mode } = api;
    await tap(45, 83);
    await sleep(800);
    await workspace(PANEL, 2500);
    await tap(...MESSAGES);
    await sleep(500);
    if (mode === "check") await shot("check-panel-menu");
    await tap(...CLOSE);
    await sleep(600);
    await move(640, 420, 200);
    if (mode === "check") await shot("check-panel");
    await workspace(SCHEMATIC);
    await tap(24, TAB_Y);
    await sleep(600);
    await setup();
    if (mode === "check") await shot("check-ready");
}

export async function play(api) {
    const { tap, fit, workspace, said, before, point, shows } = walk(api);
    const { say, click, move, drag, sleep, zoomAt, scroll, shot, mode, lengths } = api;
    const check = async name => { if (mode === "check") { await sleep(400); await shot("check-" + name); } };
    await say("intro", async () => {
        await move(520, 250, 800);
        await sleep(3000);
        await move(900, 450, 800);
        await sleep(5000);
        await move(920, 591, 800);
    });
    let view = near(FIT, CIRCUIT, 10);
    await say("open", async () => {
        const until = said("open");
        await sleep(600);
        await click(917, 586, 300);
        await sleep(2200);
        await fit();
        await zoomAt(...CIRCUIT, 10);
        await point(view, [[50, 80, 4], [50, 112, 3], [52, 140, 3], [48, 180, 4], [170, 64, 3], [168, 86, 4], [176, 116, 3]], until);
    });
    await check("open");
    await say("control", async () => {
        const until = said("control");
        await tap(...PAGE[3]);
        await sleep(500);
        await point(view, [[48, 42, 3], [48, 58, 2], [48, 78, 2], [72, 78, 4], [48, 106, 4], [48, 130, 2], [128, 78, 2], [128, 130, 4], [208, 78, 3], [204, 122, 8]], until);
    });
    await check("control");
    await say("plc", async () => {
        const until = said("plc");
        await tap(...PAGE[4]);
        await sleep(500);
        await point(view, [[140, 76, 4], [52, 62, 4], [92, 62, 2], [140, 90, 3], [240, 118, 2], [232, 162, 4], [292, 162, 3], [68, 90, 4], [248, 122, 5]], until);
    });
    await check("plc");
    await say("layout", async () => {
        const until = said("layout");
        await zoomAt(...CIRCUIT, -10);
        await tap(...PAGE[8]);
        await sleep(700);
        await zoomAt(...DRAWINGS, 12);
        await move(410, 430, 500);
        await sleep(2500);
        await move(625, 430, 600);
        await before(until);
    });
    await check("layout");
    await say("cabinet", async () => {
        const until = said("cabinet");
        await zoomAt(...DRAWINGS, -12);
        await workspace(PANEL, 1800);
        await move(...CABINET, 500);
        await sleep(1700);
        await tap(...VIEW_MENU);
        await sleep(600);
        await click(...VIEW_3D, 300);
        await sleep(2200);
        await move(400, 330, 700);
        await sleep(1000);
        await move(600, 330, 700);
        await before(until);
    });
    await check("cabinet");
    await say("wires", async () => {
        const until = said("wires");
        await drag(560, 520, 620, 512, "left", 1600);
        await sleep(400);
        await zoomAt(600, 330, 5);
        if (mode === "check") await check("near");
        await move(590, 300, 600);
        await sleep(1500);
        await move(575, 400, 700);
        await sleep(1500);
        await move(470, 330, 800);
        await before(until);
    });
    await check("wires");
    view = near(SIM, LIVE, 5);
    await say("simulation", async () => {
        const until = said("simulation");
        await workspace(SIMULATE, 2000);
        await tap(...LIVE_PAGE[3]);
        await sleep(500);
        await fit();
        await tap(SIMULATION_TAB, TAB_Y);
        await zoomAt(...LIVE, 5);
        await move(...view(48, 82), 500);
        await before(until, 9500);
        await click(...view(40, 76), 300);
        await point(view, [[72, 78, 3], [48, 130, 2], [100, 180, 3], [128, 130, 3]], until);
    });
    await check("simulation");
    await say("program", async () => {
        const until = said("program");
        await tap(...LIVE_PAGE[4]);
        await sleep(400);
        await tap(...PROGRAM_PANE);
        await sleep(500);
        if (mode === "check") await check("program-pane");
        await move(1130, 330, 500);
        await sleep(4500);
        await move(1130, 550, 600);
        await sleep(3000);
        await move(1150, 598, 500);
        await before(until);
    });
    await check("program");
    await say("part", async () => {
        const until = said("part");
        const length = lengths.part * 1000;
        await move(...view(140, 150), 600);
        // "Reset starts again from rest", "Start the motor, and watch page 4".
        await before(until, length * 0.7);
        await tap(...RESET);
        await before(until, length * 0.58);
        await tap(...LIVE_PAGE[3]);
        await sleep(300);
        await click(...view(40, 76), 300);
        await tap(...LIVE_PAGE[4]);
        // Beside the proximity switch: on it, the pointer would show its values.
        await move(...view(44, 74), 500);
        // The part travels for three seconds of the simulation.
        await shows("the input of -B1", view(60, 84), ORANGE);
        await move(...view(72, 90), 400);
        if (mode === "check") await shot("check-part-at");
        await sleep(900);
        await move(...view(250, 168), 600);
        await before(until);
    });
    await check("part");
    await say("scenarios", async () => {
        const until = said("scenarios");
        await tap(...CONTROL_PANE);
        await sleep(400);
        await scroll(1130, 500, 600);
        if (mode === "check") await check("scenario-list");
        await move(1050, 548, 500);
        await sleep(3200);
        await move(1060, 584, 400);
        await sleep(1500);
        await move(1060, 656, 900);
        await sleep(2500);
        await move(1080, 620, 500);
        await before(until);
    });
    await check("scenarios");
    await say("reports", async () => {
        const until = said("reports");
        await workspace(SCHEMATIC, 900);
        await tap(...PAGE[5]);
        await sleep(300);
        await fit();
        await zoomAt(...REPORT, 12);
        const length = lengths.reports * 1000;
        await move(560, 300, 400);
        await before(until, length * 0.62);
        if (mode === "check") await check("bill-of-materials");
        await tap(...PAGE[6]);
        await move(560, 320, 400);
        await before(until, length * 0.4);
        if (mode === "check") await check("terminal-diagram");
        await tap(...PAGE[7]);
        await move(560, 330, 400);
    });
    await check("device-list");
    await say("outro", async () => {
        await sleep(1500);
        await tap(...PAGE[2]);
        await sleep(400);
        await fit();
        await move(780, 560, 700);
    });
    await check("end");
}
