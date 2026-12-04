// Short "A short circuit, on purpose": the power circuit of the fourth example project
// in the Simulation workspace. The conveyor is started with Operate of the Simulation
// control pane; the right mouse button on the motor in the device table puts a short
// circuit into it, the motor protection switch trips and the status bar says at which
// current. One view of the window for the circuit and the device table, side by side;
// the message of the status bar comes into the picture with a view of its own.
import { SIM, near, TAB_Y, VIEW, FIT_PAGE, SIMULATION_TAB, RESET, WORKSPACE, SIMULATE } from "./walk.mjs";

// The view: the page fitted in the Simulation workspace without its Timing diagram,
// then nearer at `AT`: the motor feeder from the rails to the motor.
const AT = [360, 215];
const P = near(SIM, AT, 9);
// The device table: Operate of the start button -S3, the motor -M1 and the entry
// Short circuit of its menu. On the page: beside the motor protection switch and
// beside the motor, on no wire.
const [OPERATE, MOTOR_ROW, SHORT] = [[1070, 467], [1000, 352], [1044, 369]];
const [REST, SWITCH, MOTOR] = [P(100, 96), P(96, 80), P(96, 172)];

export const start = "window";
export const before = ["window"];
// The window never changes: `tripped` only says from when the message is shown.
export const views = { window: async () => {}, tripped: async () => {} };
export const PARTS = {
    page: { view: "window", from: [262, 244, 208, 432], to: [20, 392, 430, 893] },
    devices: { view: "window", from: [988, 270, 290, 330], to: [470, 392, 590, 671] },
    message: { view: "tripped", from: [1100, 697, 152, 22], to: [470, 1100, 590, 85] },
};
export const FOOTER = [1370, "openecraft.org"];
export const CAPTIONS = {
    hook: ["A short circuit,", "on purpose."],
    fault: ["Right-click the motor:", "Short circuit."],
    trip: ["Q1 trips at once,", "at 920 A."],
    end: ["Free. Open source.", "Runs in your browser."],
};

// The fourth example is open in the Simulation workspace: its power circuit, near, the
// simulation at rest.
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
const look = ({ mode, shot }, name) => mode === "check" ? shot("short-fault-" + name) : null;

export async function play(api) {
    const { say, tap, glide, drag, sleep, show } = api;
    await say("hook", async () => {
        await tap(...OPERATE, 400);
        await glide(...REST, 500);
    });
    await look(api, "runs");
    await say("fault", async () => {
        const began = Date.now();
        await sleep(1400);
        await glide(...MOTOR_ROW, 500);
        await sleep(300);
        // The right mouse button, pressed and let go at one place.
        await drag(...MOTOR_ROW, ...MOTOR_ROW, "right", 200);
        await sleep(400);
        await look(api, "menu");
        await glide(...SHORT, 400);
        // "... and pick Short circuit."
        await sleep(Math.max(0, 4600 - (Date.now() - began)));
        await tap(...SHORT, 100);
        await glide(...SWITCH, 500);
    });
    await look(api, "tripped");
    await say("trip", async () => {
        await show("tripped");
        await show("window");
        await glide(...SWITCH, 300);
        await sleep(2200);
        await glide(...MOTOR, 700);
    });
    await look(api, "dead");
    await say("end", async () => {
        await glide(...REST, 900);
    });
}
