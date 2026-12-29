// Opens the real editor and panel in a headless Chrome and saves what they show. See README.md.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";

const [out = "frames", only = "pc,phone,themes"] = process.argv.slice(2);
const here = import.meta.dirname;
const root = resolve(here, "../..");
const CHROME = process.env.CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".svg": "image/svg+xml" };
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const server = createServer((req, res) => {
  const path = new URL(req.url, "http://x").pathname;
  const file = path === "/phone.html" ? join(here, "phone.html")
    : path.startsWith("/panel/") ? join(root, "panel/dist", path.slice(7) || "index.html")
    : join(root, "agent/editor/dist", path === "/" ? "index.html" : path);
  try {
    const body = readFileSync(file);
    res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));
const site = `http://127.0.0.1:${server.address().port}`;

const profile = mkdtempSync(join(tmpdir(), "readme-images-"));
const chrome = spawn(CHROME, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "--hide-scrollbars", "about:blank"]);
const address = await new Promise((done, fail) => {
  let text = "";
  chrome.stderr.on("data", (d) => {
    text += d;
    const found = text.match(/ws:\/\/(\S+?)\/devtools/);
    if (found) done(found[1]);
  });
  chrome.once("exit", () => fail(new Error(text)));
});
const tab = (await (await fetch(`http://${address}/json`)).json()).find((t) => t.type === "page");
const ws = new WebSocket(tab.webSocketDebuggerUrl);
await new Promise((done) => (ws.onopen = done));
let last = 0;
const waiting = new Map();
ws.onmessage = ({ data }) => {
  const { id, result, error } = JSON.parse(data);
  if (id) error ? waiting.get(id).fail(new Error(error.message)) : waiting.get(id).done(result);
};
const cdp = (method, params = {}) =>
  new Promise((done, fail) => {
    waiting.set(++last, { done, fail });
    ws.send(JSON.stringify({ id: last, method, params }));
  });
const run = async (code) => {
  const { result, exceptionDetails } = await cdp("Runtime.evaluate", { expression: code, awaitPromise: true, returnByValue: true });
  if (exceptionDetails) throw new Error(`${code}\n${exceptionDetails.exception?.description}`);
  return result.value;
};
const shot = async (file) => writeFileSync(file, Buffer.from((await cdp("Page.captureScreenshot", { format: "png" })).data, "base64"));
const open = async (path, width, height, scale) => {
  await cdp("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: scale, mobile: false });
  await cdp("Page.navigate", { url: site + path });
  await sleep(1800);
  await run("document.fonts.ready.then(() => true)");
};

/** Saves ten pictures a second while `script` runs, with the time each one stays on screen. */
async function record(name, script) {
  const dir = join(out, name);
  mkdirSync(dir, { recursive: true });
  const times = [];
  let going = true;
  const loop = (async () => {
    while (going) {
      const start = performance.now();
      const file = `${String(times.length).padStart(4, "0")}.png`;
      await shot(join(dir, file));
      await sleep(Math.max(0, 100 - (performance.now() - start)));
      times.push([file, Math.round(performance.now() - start)]);
    }
  })();
  try {
    await script();
  } finally {
    going = false;
    await loop;
  }
  writeFileSync(join(dir, "times.json"), JSON.stringify(times));
  console.log(name, times.length, "frames");
}

const mouse = (type, x, y, buttons = 0) =>
  cdp("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount: 1 });
/** The middle of an element, as JavaScript that finds it in the page. */
const middle = async (find) => {
  const at = await run(`(() => { const r = (${find}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2] })()`);
  return at;
};
const byText = (text, scope = "document") => `[...${scope}.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(${JSON.stringify(text)}))`;

async function pc() {
  await open("/", 1200, 720, 1);
  // Headless Chrome has no cursor to show.
  await run(`document.body.insertAdjacentHTML("beforeend", '<svg id="cursor" width="26" height="26" viewBox="0 0 24 24" style="position:fixed;z-index:9999;pointer-events:none;left:600px;top:620px"><path d="M4 2l15 11-7 1 4 7-3 1-4-7-5 5z" fill="#fff" stroke="#000" stroke-width="1.5"/></svg>') ?? true`);
  let at = [600, 620];
  const go = async (to, buttons = 0) => {
    const from = at;
    for (let i = 1; i <= 12; i++) {
      const t = i / 12, e = t * t * (3 - 2 * t);
      at = [from[0] + (to[0] - from[0]) * e, from[1] + (to[1] - from[1]) * e];
      await run(`cursor.style.left='${at[0] - 4}px', cursor.style.top='${at[1] - 2}px'`);
      await mouse("mouseMoved", ...at, buttons);
      await sleep(30);
    }
  };
  const click = async (find, pause = 700) => {
    await run(`(${find}).scrollIntoView({ block: "nearest" })`);
    await go(await middle(find));
    await mouse("mousePressed", ...at, 1);
    await mouse("mouseReleased", ...at);
    await sleep(pause);
  };
  // A list opens outside the page, where it can't be captured, so it only changes.
  const choose = async (find, value) => {
    await go(await middle(find));
    await sleep(250);
    await run(`(() => { const s = ${find}; Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value").set.call(s, ${JSON.stringify(value)}); s.dispatchEvent(new Event("change", { bubbles: true })) })()`);
    await sleep(900);
  };
  await record("pc", async () => {
    await sleep(900);
    await click(byText("System", `document.querySelector(".pages-list")`), 1100);
    await click(byText("Add page"), 900);
    await click(byText("Empty", `document.querySelector(".templates")`));
    await click(byText("Processor", `document.querySelector(".palette")`));
    await click(byText("Button", `document.querySelector(".palette")`));
    const cell = await run(`(() => { const r = document.querySelector(".layer").getBoundingClientRect(); return [r.width / 4, r.height / 2] })()`);
    await go(await middle(`document.querySelectorAll(".block")[1]`));
    await mouse("mousePressed", ...at, 1);
    await go([at[0] + cell[0], at[1] + cell[1]], 1);
    await sleep(300);
    await mouse("mouseReleased", ...at);
    await sleep(600);
    await click(byText("New shortcut"));
    const name = `[...document.querySelectorAll("fieldset label")].find((l) => l.textContent.trim().startsWith("Name")).querySelector("input")`;
    await click(name, 200);
    await run(`(${name}).select()`);
    for (const letter of "Mute mic") {
      await cdp("Input.insertText", { text: letter });
      await sleep(70);
    }
    await click(`document.querySelector('.icons [aria-label="mic"]')`, 400);
    await click(byText("Keys"), 400);
    await click(byText("Ctrl"), 250);
    await click(byText("Shift"), 250);
    await choose(`[...document.querySelectorAll("label")].find((l) => l.textContent.trim().startsWith("KeyChoose")).querySelector("select")`, "M");
    await choose(`document.querySelector(".top__theme select")`, "modern");
    await choose(`document.querySelector(".top__theme select")`, "retro");
    await click(byText("Save"), 2200);
  });
}

async function phone() {
  await open("/phone.html", 900, 480, 1);
  const inside = `document.querySelector("iframe").contentDocument`;
  const tap = async (find, pause) => {
    const at = await run(`(() => { const f = document.querySelector("iframe").getBoundingClientRect(), r = (${find}).getBoundingClientRect(); return [f.x + r.x + r.width / 2, f.y + r.y + r.height / 2] })()`);
    await run(`tap(${at})`);
    await sleep(180);
    await mouse("mousePressed", ...at, 1);
    await mouse("mouseReleased", ...at);
    await sleep(pause);
  };
  const page = (name, pause = 1500) => tap(`${inside}.querySelector('.dots [aria-label="${name}"]')`, pause);
  await record("phone", async () => {
    await sleep(1200);
    await tap(byText("Files", inside), 1700);
    await page("System", 2200);
    await page("Media", 1300);
    await tap(`${inside}.querySelector('.media [aria-label="Pause"], [aria-label="Pause"]')`, 1100);
    await page("Today");
    await tap(`[...${inside}.querySelectorAll("button")].find((b) => b.textContent.includes("Buy coffee"))`, 1200);
    await page("Focus", 1200);
    await tap(byText("Start", inside), 2200);
    await page("Wellness", 1200);
    await tap(`[...${inside}.querySelectorAll("button")].find((b) => /afternoon/i.test(b.textContent + b.getAttribute("aria-label")))`, 1500);
    await page("Main", 900);
  });
}

async function themes() {
  mkdirSync(join(out, "themes"), { recursive: true });
  for (const id of ["retro", "modern", "terminal", "minimal", "eink"]) {
    await open(`/panel/?theme=${id}`, 780, 360, 1);
    await shot(join(out, "themes", `${id}.png`));
  }
  console.log("themes 5 pictures");
}

try {
  await cdp("Page.enable");
  await cdp("Page.addScriptToEvaluateOnNewDocument", { source: readFileSync(join(here, "mock.js"), "utf8") });
  for (const [name, take] of Object.entries({ pc, phone, themes })) if (only.split(",").includes(name)) await take();
} finally {
  await cdp("Browser.close").catch(() => {});
  if (chrome.exitCode === null) await new Promise((done) => chrome.once("exit", done));
  server.close();
  await sleep(500);
  rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
}
