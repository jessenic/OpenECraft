// Short "Which contactor switched, and when?": the control circuit of the third
// example project in the Simulation workspace beside the window of the Timing
// diagram. A click on the start button; the diagram draws mains and star coming on
// and, when the timer has run, star going off and delta coming on. One view of the
// window, two parts: the circuit and the diagram.
import { SIM, near, walk, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, PAUSE, RESET, TIMING, WORKSPACE, SIMULATE, ORANGE } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its docked Timing
// diagram, then smaller at `AT`, so that the circuit is beside the window.
const AT = [215, 400];
const P = near(SIM, AT, -5);
// The start button -S2, the coil of the delta contactor -K3 and where the pointer
// rests: on no wire.
const [START, DELTA, REST] = [P(40, 88), P(200, 200), P(100, 60)];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [268, 276, 272, 276], to: [140, 392, 800, 812] },
    diagram: { view: "window", from: [550, 215, 708, 280], to: [20, 1240, 1040, 412] },
};
export const FOOTER = [1720, "openecraft.org"];
export const CAPTIONS = {
    hook: ["Which contactor", "switched, and when?"],
    start: ["Start the motor.", "The diagram records it."],
    delta: ["Star goes off,", "delta comes on."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The third example is open in the Simulation workspace: its control circuit, small,
// the window of the Timing diagram beside it, the simulation at rest.
export async function prepare({ click, move, sleep, zoomAt }) {
    await click(875, 513, 250);
    await sleep(3500);
    await click(...WORKSPACE, 250);
    await sleep(700);
    await click(...SIMULATE, 250);
    await sleep(3000);
    // The docked Timing diagram makes room for the page.
    await click(308, 570, 250);
    await sleep(900);
    await click(83, 319, 250);
    await sleep(1200);
    await click(VIEW, TAB_Y, 250);
    await sleep(500);
    await click(...FIT_PAGE, 250);
    await sleep(900);
    await click(SIMULATION_TAB, TAB_Y, 250);
    await sleep(500);
    await zoomAt(...AT, -5);
    await click(...TIMING, 250);
    await sleep(900);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-timing-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    const { shows } = walk(api);
    await say("hook", async () => {
        // The diagram starts with the video; the pointer waits on no wire, where it
        // would show the voltage of it.
        await tap(...RESET, 300);
        await glide(...P(60, 112), 700);
    });
    await look(api, "rest");
    await say("start", async () => {
        await sleep(300);
        await tap(...START, 250);
        await glide(...REST, 400);
    });
    await look(api, "star");
    await say("delta", async () => {
        await shows("delta", DELTA, ORANGE, 15000);
        await sleep(1200);
        // The diagram stands still.
        await tap(...PAUSE, 300);
        await glide(...REST, 400);
    });
    await look(api, "delta");
    await say("end", async () => {
        await sleep(600);
    });
}
