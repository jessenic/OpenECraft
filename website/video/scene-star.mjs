// Short "Star first, then delta": the control circuit of the third example project in
// the Simulation workspace. A click on the start button, the star
// contactor picks up, the timer runs out and the delta contactor takes over; a click
// on the stop button ends it. One view of the window, one part: the circuit without
// its lamps.
import { SIM, near, walk, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE, ORANGE } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `LIVE`.
const LIVE = [517, 277];
const P = near(SIM, LIVE, 5);
// The start button -S2, the stop button -S1, the coil of the delta contactor -K3, and
// where the pointer rests: on no wire.
const [START, STOP, DELTA, REST] = [P(40, 88), P(40, 64), P(200, 200), P(96, 62)];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [262, 226, 380, 448], to: [40, 392, 1000, 1179] },
};
export const FOOTER = [1680, "openecraft.org"];
export const CAPTIONS = {
    hook: ["Star-delta,", "simulated."],
    start: ["Press Start.", "It starts in star."],
    delta: ["The timer runs out:", "delta takes over."],
    stop: ["Press Stop.", "Everything is off."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The third example is open in the Simulation workspace: its control circuit, the
// simulation at rest.
export async function prepare({ click, move, sleep, zoomAt }) {
    await click(875, 513, 250);
    await sleep(3500);
    await click(...WORKSPACE, 250);
    await sleep(700);
    await click(...SIMULATE, 250);
    await sleep(3000);
    // The Timing diagram makes room for the page.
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
    await zoomAt(...LIVE, 5);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-star-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    const { shows } = walk(api);
    await say("hook", async () => {
        await glide(START[0] + 16, START[1] + 10, 900);
    });
    await look(api, "rest");
    await say("start", async () => {
        await sleep(1000);
        await tap(...START, 250);
        await glide(...REST, 400);
    });
    await look(api, "star");
    await say("delta", async () => {
        await shows("delta", DELTA, ORANGE, 15000);
        await sleep(600);
    });
    await look(api, "delta");
    await say("stop", async () => {
        await tap(...STOP, 350);
        await glide(...REST, 400);
    });
    await look(api, "stop");
    await say("end", async () => {
        await glide(REST[0] + 40, REST[1] + 10, 900);
    });
}
