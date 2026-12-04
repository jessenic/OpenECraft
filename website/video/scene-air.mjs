// Short "Compressed air, simulated": the pneumatic circuit of the fifth example project
// in the Simulation workspace. Operate of the selector switch -S2 in the Simulation
// control pane switches the valve of the clamping cylinder: the hoses change between
// pressure and vented, the cylinder extends and its position switch -BG1 reports; the
// switch once more, and it goes back. One view of the window, two parts: the circuit
// and the first rows of the device table.
import { SIM, near, walk, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE, GREEN } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `AT`: both cylinders with their valves.
const AT = [481, 300];
const P = near(SIM, AT, 9);
// The device table: Operate of the selector switch -S2 and the state of the position
// switch -BG1, which turns green when the part is clamped. On the page: beside the
// clamping cylinder, beside the hoses to its two sides, and where the pointer rests.
const [OPERATE, CLAMPED] = [[1070, 375], [1119, 421]];
const [CYLINDER, CAP_SIDE, ROD_SIDE, REST] = [P(118, 44), P(70, 56), P(104, 54), P(140, 62)];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [245, 228, 475, 320], to: [20, 392, 1040, 701] },
    devices: { view: "window", from: [988, 270, 284, 162], to: [140, 1120, 800, 456] },
};
export const FOOTER = [1650, "openecraft.org"];
export const CAPTIONS = {
    hook: ["Compressed air,", "simulated."],
    clamp: ["Switch the valve:", "the cylinder extends."],
    hoses: ["Red: pressure.", "Blue: vented."],
    release: ["Switch it off:", "it goes back."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The fifth example is open in the Simulation workspace: its pneumatic circuit, near,
// the simulation at rest.
export async function prepare({ click, move, sleep, zoomAt }) {
    await click(868, 637, 250);
    await sleep(3500);
    await click(...WORKSPACE, 250);
    await sleep(700);
    await click(...SIMULATE, 250);
    await sleep(3000);
    // The Timing diagram makes room for the page.
    await click(308, 570, 250);
    await sleep(900);
    await click(VIEW, TAB_Y, 250);
    await sleep(500);
    await click(...FIT_PAGE, 250);
    await sleep(900);
    await click(SIMULATION_TAB, TAB_Y, 250);
    await sleep(500);
    await zoomAt(...AT, 9);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-air-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    const { shows } = walk(api);
    await say("hook", async () => {
        await glide(REST[0] + 30, REST[1] + 30, 900);
    });
    await look(api, "rest");
    await say("clamp", async () => {
        await sleep(400);
        await tap(...OPERATE, 300);
        await glide(...CYLINDER, 500);
        await shows("part clamped", CLAMPED, GREEN, 10000);
    });
    await look(api, "clamped");
    await say("hoses", async () => {
        await glide(...CAP_SIDE, 500);
        await sleep(1300);
        await glide(...ROD_SIDE, 500);
    });
    await look(api, "hoses");
    await say("release", async () => {
        await sleep(300);
        await tap(...OPERATE, 300);
        await glide(...CYLINDER, 500);
    });
    await look(api, "released");
    await say("end", async () => {
        await glide(...REST, 900);
    });
}
