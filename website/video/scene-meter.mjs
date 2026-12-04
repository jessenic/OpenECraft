// Short "No multimeter needed": the power circuit of the third example project in the
// Simulation workspace. The motor is started with Operate of the Simulation control
// pane; the pointer rests on the motor and reads its voltage, current, power and speed
// while star changes to delta, then on a contact of the mains contactor. One view of the window, two parts:
// the circuit and the first rows of the device table.
import { SIM, near, walk, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE, GREEN } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `AT`.
const AT = [230, 361];
const P = near(SIM, AT, 7);
// Operate of the start button -S2 in the device table, the motor, the main contacts
// of the delta contactor -K3 and where the pointer rests: on no wire.
const [OPERATE, MOTOR, CONTACT, REST] = [[1071, 511], P(60, 204), P(140, 136), P(104, 84)];
// The state of -K3 in the device table, which turns green with delta (on the page the
// values of the motor cover the contactor), and a main contact of -K1.
const [K3_ON, MAINS] = [[1119, 375], [CONTACT[0] - 179, CONTACT[1]]];

export const start = "window";
export const before = ["window"];
export const views = { window: async () => {} };
export const PARTS = {
    page: { view: "window", from: [313, 275, 524, 360], to: [28, 392, 1024, 703] },
    values: { view: "window", from: [988, 270, 284, 162], to: [28, 1130, 1024, 584] },
};
export const FOOTER = [1800, "openecraft.org"];
export const CAPTIONS = {
    hook: ["No multimeter", "needed."],
    motor: ["Point at the motor:", "volts, amperes, watts."],
    delta: ["Star: 230 V.", "Delta: 400 V."],
    wire: ["Every wire and contact", "reads like this."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The third example is open in the Simulation workspace: its power circuit, near, the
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
    await click(VIEW, TAB_Y, 250);
    await sleep(500);
    await click(...FIT_PAGE, 250);
    await sleep(900);
    await click(SIMULATION_TAB, TAB_Y, 250);
    await sleep(500);
    await zoomAt(...AT, 7);
    await click(...RESET, 250);
    await sleep(600);
    await move(...REST, 400);
    await sleep(600);
}

// A check run writes a picture of the window after each step.
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-meter-" + name) : null;

export async function play(api) {
    const { say, tap, glide, sleep } = api;
    const { shows } = walk(api);
    await say("hook", async () => {
        await glide(REST[0] + 30, REST[1] + 40, 900);
    });
    await look(api, "rest");
    await say("motor", async () => {
        // The timer of the star runs five seconds of the simulation: delta is to come
        // in the middle of the next text.
        await sleep(2200);
        await tap(...OPERATE, 300);
        await glide(...MOTOR, 500);
    });
    await look(api, "star");
    await say("delta", async () => {
        await shows("delta", K3_ON, GREEN, 15000);
        await glide(MOTOR[0] + 2, MOTOR[1], 200);
    });
    await look(api, "delta");
    await say("wire", async () => {
        await glide(...MAINS, 600);
    });
    await look(api, "contact");
    await say("end", async () => {
        await glide(...REST, 900);
    });
}
