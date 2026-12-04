// The video "star-delta starter": a walk through the third example project, from its
// power circuit to its reports, and its start in the simulation. Its steps, for
// record.mjs; its texts are star-delta.json. Nothing is drawn: the example is opened
// from the start page and looked at with Ctrl and the mouse wheel.

import { FIT, SIM, near, walk, TAB_Y, TOOLS, SIMULATION_TAB, SIMULATION, PAUSE, RESET, TIMING, SCHEMATIC, REPORT } from "./walk.mjs";

// The pages of the navigator in the Schematic workspace, and the tabs of the two
// schematic pages above the page in the Simulation workspace.
const PAGE = { 2: [100, 270], 3: [100, 303], 4: [100, 338], 5: [100, 364], 6: [100, 390], 7: [100, 416], 8: [100, 442] };
const LIVE_TAB = { 2: [258, 181], 3: [378, 181] };
// The views: the feeder of the power circuit and its 24 V supply, the control circuit
// whole, its first current path, its coils, the circuit in the simulation.
const [FEEDER, SUPPLY, CONTROL, HOLD, COILS, LIVE] = [[415, 266], [929, 202], [545, 315], [258, 221], [323, 496], [517, 277]];

// Before the camera starts: the Simulation workspace without its Timing diagram.
export async function prepare(api) {
    await walk(api).setup();
}

export async function play(api) {
    const { tap, fit, workspace, said, before, point } = walk(api);
    const { say, click, move, sleep, zoomAt, scroll, shot, mode } = api;
    const check = async name => { if (mode === "check") { await sleep(400); await shot("check-" + name); } };
    await say("intro", async () => {
        await move(520, 250, 800);
        await sleep(4500);
        await move(900, 400, 800);
        await sleep(6000);
        await move(880, 518, 800);
    });
    await say("open", async () => {
        await sleep(1500);
        await click(875, 513, 300);
        await sleep(2200);
        await move(110, 244, 500);
        await sleep(600);
        await move(110, 442, 1800);
        await sleep(300);
        await fit();
        await move(640, 430, 400);
    });
    await check("open");
    let view = near(FIT, FEEDER, 14);
    await say("rails", async () => {
        const until = said("rails");
        await zoomAt(...FEEDER, 14);
        await sleep(1200);
        await point(view, [[30, 22, 2], [30, 30, 1], [30, 38, 3], [30, 46, 4], [30, 54, 4], [150, 46, 6], [150, 54, 6]], until);
    });
    await check("rails");
    await say("feeder", async () => {
        await point(view, [[52, 70, 3], [50, 98, 5], [52, 134, 5], [100, 106, 3], [132, 134, 4]], said("feeder"));
    });
    await check("feeder");
    const down = (x, y) => { const [px, py] = view(x, y); return [px, py - 200]; };
    await say("motor", async () => {
        const until = said("motor");
        await scroll(640, 430, 200);
        await point(down, [[52, 162, 2], [50, 200, 3], [50, 186, 4], [164, 162, 5], [228, 198, 7], [132, 134, 5]], until);
    });
    await check("motor");
    await say("cable", async () => {
        await point(down, [[52, 174, 4], [70, 176, 2], [92, 174, 3]], said("cable"));
    });
    await check("cable");
    await say("supply", async () => {
        const until = said("supply");
        await scroll(640, 430, -200);
        await zoomAt(...FEEDER, -14);
        view = near(FIT, SUPPLY, 14);
        await zoomAt(...SUPPLY, 14);
        await point(view, [[292, 64, 2], [290, 86, 3], [296, 114, 3], [320, 114, 5], [300, 120, 7]], until);
    });
    await check("supply");
    await say("control", async () => {
        const until = said("control");
        await zoomAt(...SUPPLY, -14);
        await tap(...PAGE[3]);
        await sleep(500);
        view = near(FIT, CONTROL, 6);
        await zoomAt(...CONTROL, 6);
        await point(view, [[26, 30, 1], [330, 30, 2], [330, 230, 1]], until);
    });
    await check("control");
    await say("hold", async () => {
        const until = said("hold");
        await zoomAt(...CONTROL, -6);
        view = near(FIT, HOLD, 16);
        await zoomAt(...HOLD, 16);
        await point(view, [[48, 66, 2], [48, 90, 2], [72, 90, 5], [48, 42, 9]], until);
    });
    await check("hold");
    await say("timer", async () => {
        const until = said("timer");
        await zoomAt(...HOLD, -16);
        view = near(FIT, COILS, 14);
        await zoomAt(...COILS, 14);
        await point(view, [[48, 200, 2], [108, 200, 2], [148, 200, 3], [108, 204, 3], [148, 128, 8], [208, 128, 3], [208, 200, 5], [148, 160, 4], [208, 160, 4]], until);
    });
    await check("timer");
    const IMAGE = view(150, 214);
    const image = near(view, IMAGE, 8);
    await say("image", async () => {
        const until = said("image");
        await zoomAt(...IMAGE, 8);
        await point(image, [[148, 204, 3], [162, 210, 4], [162, 214, 4], [162, 218, 5], [146, 200, 4]], until);
    });
    await check("image");
    await say("simulation", async () => {
        await zoomAt(...IMAGE, -8);
        await zoomAt(...COILS, -14);
        await tap(TOOLS, TAB_Y);
        await sleep(500);
        await click(...SIMULATION, 300);
        await sleep(1600);
        await fit();
        await tap(SIMULATION_TAB, TAB_Y);
        await zoomAt(...LIVE, 5);
        await move(1010, 226, 400);
        await sleep(500);
        await move(1060, 226, 300);
        await sleep(600);
        await move(1140, 226, 300);
        await sleep(500);
        await tap(...RESET);
    });
    await check("simulation");
    view = near(SIM, LIVE, 5);
    await say("start", async () => {
        const until = said("start");
        await move(...view(46, 92), 500);
        await sleep(500);
        await click(...view(40, 88), 300);
        await sleep(500);
        await tap(...PAUSE);
        await point(view, [[72, 90, 3], [108, 204, 2], [148, 204, 3], [276, 204, 4], [148, 128, 2]], until - 800);
        await move(...PAUSE, 400);
    });
    await check("start");
    await say("delta", async () => {
        const until = said("delta");
        await sleep(600);
        await tap(...PAUSE);
        await point(view, [[148, 132, 5], [208, 164, 3], [208, 204, 3], [336, 204, 3]], until - 900);
        await tap(...PAUSE);
    });
    await check("delta");
    await say("timing", async () => {
        const until = said("timing");
        await tap(...TIMING);
        await sleep(800);
        await move(640, 262, 400);
        await sleep(800);
        await move(760, 262, 500);
        await sleep(1200);
        await move(780, 294, 400);
        await sleep(1200);
        await move(800, 278, 400);
        if (mode === "check") await check("timing");
        await before(until, 600);
        await tap(1246, 157);
    });
    await say("power", async () => {
        const until = said("power");
        await tap(...PAUSE);
        await tap(...LIVE_TAB[2]);
        await sleep(800);
        await point(view, [[90, 60, 2], [90, 150, 3]], until - 8500);
        await move(...view(60, 204), 500);
        await before(until);
    });
    await check("power");
    await say("stop", async () => {
        await tap(...LIVE_TAB[3]);
        await sleep(600);
        await click(...view(40, 64), 400);
        await sleep(400);
        await move(...view(120, 150), 400);
        await sleep(1800);
        if (mode === "check") await check("stopped");
        await workspace(SCHEMATIC, 800);
    });
    await check("stop");
    await say("reports", async () => {
        const until = said("reports");
        await tap(...PAGE[5]);
        await sleep(300);
        await fit();
        await zoomAt(...REPORT, 12);
        await move(560, 250, 400);
        await before(until, 8500);
        if (mode === "check") await check("cable-overview");
        await tap(...PAGE[6]);
        await move(560, 300, 500);
        await before(until, 4200);
        if (mode === "check") await check("cable-diagram");
        await tap(...PAGE[4]);
        await move(560, 330, 500);
    });
    await check("terminal-diagram");
    await say("lists", async () => {
        const until = said("lists");
        await tap(...PAGE[7]);
        await move(560, 330, 500);
        await before(until, 3600);
        if (mode === "check") await check("device-list");
        await tap(...PAGE[8]);
        await move(560, 300, 500);
    });
    await check("bill-of-materials");
    await say("outro", async () => {
        await sleep(1500);
        await tap(...PAGE[2]);
        await sleep(400);
        await fit();
        await move(780, 520, 700);
    });
    await check("end");
}
