// Short "A PLC program, running in the schematic": the fourth example project in the
// Simulation workspace with the pane PLC program. A click on the start button of
// page 3 starts the conveyor; on page 4 the feedback of the contactor arrives, the
// part reaches the proximity switch and the program fires the ejector valve. One view
// of the window, two parts: the page and the inputs and outputs of the program.
import { SIM, near, walk, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE, PROGRAM_PANE, ORANGE } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `AT`.
const AT = [517, 277];
const P = near(SIM, AT, 5);
// The pages 3 and 4 in the navigator, the start button -S3 of page 3; on page 4 the
// inputs of the proximity switch and of the feedback, the ejector valve, and where
// the pointer rests.
const [PAGE_3, PAGE_4, START] = [[70, 320], [95, 354], P(40, 76)];
const [SENSOR, FEEDBACK, VALVE, REST] = [P(60, 84), P(140, 84), P(240, 160), P(180, 60)];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [270, 245, 560, 310], to: [20, 392, 1040, 576] },
    values: { view: "window", from: [988, 512, 284, 148], to: [28, 1010, 1024, 534] },
};
export const FOOTER = [1650, "openecraft.org"];
export const CAPTIONS = {
    hook: ["A PLC program,", "running in the schematic."],
    start: ["Start the conveyor.", "A part travels."],
    sensor: ["The sensor sees it:", "the program ejects it."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The fourth example is open in the Simulation workspace: the inputs and outputs of
// its PLC, the pane PLC program, the simulation at rest.
export async function prepare({ click, move, sleep, zoomAt }) {
    await click(917, 586, 250);
    await sleep(3500);
    await click(...WORKSPACE, 250);
    await sleep(700);
    await click(...SIMULATE, 250);
    await sleep(3000);
    // The Timing diagram makes room for the page.
    await click(308, 570, 250);
    await sleep(900);
    // Both pages once, so that each is drawn whole when the camera runs.
    await click(...PAGE_3, 250);
    await sleep(900);
    await click(...PAGE_4, 250);
    await sleep(900);
    await click(VIEW, TAB_Y, 250);
    await sleep(500);
    await click(...FIT_PAGE, 250);
    await sleep(900);
    await click(SIMULATION_TAB, TAB_Y, 250);
    await sleep(500);
    await zoomAt(...AT, 5);
    await click(...PROGRAM_PANE, 250);
    await sleep(700);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-plc-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    const { shows } = walk(api);
    await say("hook", async () => {
        await glide(REST[0] + 30, REST[1] + 30, 900);
    });
    await look(api, "rest");
    await say("start", async () => {
        // The part travels for three seconds of the simulation: it is to arrive while
        // the next text is spoken.
        await sleep(1500);
        await tap(...PAGE_3, 300);
        await sleep(300);
        await tap(...START, 300);
        await sleep(600);
        await tap(...PAGE_4, 300);
        // Below the input: on it, the pointer would show its values.
        await glide(FEEDBACK[0] + 4, FEEDBACK[1] + 30, 400);
    });
    await look(api, "runs");
    await say("sensor", async () => {
        await glide(SENSOR[0] - 22, SENSOR[1] + 6, 500);
        await shows("the input of -B1", SENSOR, ORANGE, 15000);
        await sleep(500);
        await glide(VALVE[0] + 14, VALVE[1] + 10, 600);
    });
    await look(api, "part");
    await say("end", async () => {
        await glide(...REST, 900);
    });
}
