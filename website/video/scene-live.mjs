// Short "Does your circuit work?": the second example project in the Simulation
// workspace. At rest the wires show what is live, a click on the start button lets the
// relay pick up and hold itself, a click on the stop button lets it drop out. One
// view of the window, one part: the circuit.
import { SIM, near, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `LIVE`.
const LIVE = [247, 300];
const P = near(SIM, LIVE, 8);
// The start button -S2 and the stop button -S1, and where the pointer rests: on no wire.
const [START, STOP, REST] = [P(60, 124), P(60, 96), P(118, 76)];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [335, 233, 480, 444], to: [60, 400, 960, 888] },
};
export const FOOTER = [1420, "openecraft.org"];
export const CAPTIONS = {
    hook: ["Does your circuit work?", "Run it."],
    colours: ["Red is live.", "Grey is dead."],
    start: ["Click Start:", "the relay holds itself."],
    stop: ["Click Stop:", "it drops out."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The second example is open in the Simulation workspace: its circuit, the simulation
// at rest.
export async function prepare({ click, move, sleep, zoomAt }) {
    await click(895, 440, 250);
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
    await zoomAt(...LIVE, 8);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-live-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    await say("hook", async () => {
        await glide(REST[0] + 20, REST[1] + 30, 900);
    });
    await look(api, "rest");
    await say("colours", async () => {
        await glide(...P(130, 34), 700);
        await sleep(900);
        await glide(...P(130, 212), 900);
        await sleep(900);
        await glide(...P(186, 150), 700);
    });
    await say("start", async () => {
        await glide(START[0] + 16, START[1] + 10, 500);
        await sleep(300);
        await tap(...START, 250);
        await glide(...REST, 500);
    });
    await look(api, "on");
    await say("stop", async () => {
        await tap(...STOP, 350);
        await glide(...REST, 500);
    });
    await look(api, "off");
    await say("end", async () => {
        await glide(REST[0] + 40, REST[1] + 10, 900);
    });
}
