// The strip at the foot of the page: the cast of the games walking home (footer/, a Journey scene of its own).
// Point at one and it stops and says its name; a click opens its card on the games page. On touch the first tap names it.
import { palette } from "./background.js";

const W = 500, H = 100; // the scene's own size, as in footer/src/curtain.rs
const GAMES = "https://ujjwalvivek.com/games/";
const READY = "curtain:first-frame";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// The page takes the first unnamed canvas for the header's, so let the header have its own first.
async function headerSettled() {
  for (let i = 0; i < 80 && !document.getElementById("game-canvas"); i++) await wait(100);
}

// With navigator.gpu but no adapter, the engine panics instead of falling back to WebGL2.
async function preferWorkingBackend() {
  if (!navigator.gpu) return;
  if (await navigator.gpu.requestAdapter().catch(() => null)) return;
  try {
    Object.defineProperty(Navigator.prototype, "gpu", { get: () => undefined, configurable: true });
  } catch (e) {}
}

async function start() {
  await headerSettled();
  await preferWorkingBackend();
  const mod = await import("/footer/footer.js");
  // The engine appends its canvas to <body> at the window's size and focuses it: hold it off-screen until the first frame.
  const focus = HTMLCanvasElement.prototype.focus;
  HTMLCanvasElement.prototype.focus = function () {};
  let canvas = null;
  const holding = new MutationObserver((records) => {
    for (const node of records.flatMap((r) => [...r.addedNodes]))
      if (!canvas && node instanceof HTMLCanvasElement && !node.id) {
        canvas = node;
        canvas.id = "foot-canvas";
        canvas.style.cssText += `;position:fixed;left:-10000px;top:0;width:${W * 2}px;height:${H * 2}px;visibility:hidden;`;
      }
  });
  holding.observe(document.body, { childList: true });
  try {
    const ready = new Promise((resolve) => addEventListener(READY, resolve, { once: true }));
    await mod.default();
    await Promise.race([ready, wait(20000).then(() => Promise.reject(new Error("no first frame")))]);
    if (!canvas) throw new Error("no canvas");
    for (const p of ["position", "left", "top", "width", "height", "visibility", "cursor"]) canvas.style.removeProperty(p);
    canvas.removeAttribute("tabindex");
    return { mod, canvas };
  } finally {
    HTMLCanvasElement.prototype.focus = focus;
    holding.disconnect();
  }
}

export async function mountFooter(host) {
  const { mod, canvas } = await start();
  host.append(canvas);

  // The page drifts between amber and violet; the scene is drawn in the same colours.
  const buf = new Float32Array(18);
  const colours = () => {
    ["primary", "secondary", "accent", "background", "accent", "accent"].forEach((key, i) => {
      for (let c = 0; c < 3; c++) buf[i * 3 + c] = parseInt(palette[key].slice(1 + c * 2, 3 + c * 2), 16) / 255;
    });
    mod.set_palette(buf);
  };
  let timer = 0;
  new IntersectionObserver(([entry]) => {
    mod.set_paused(!entry.isIntersecting);
    clearInterval(timer);
    if (entry.isIntersecting) timer = setInterval(colours, 200);
  }).observe(host);
  colours();
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const motion = () => mod.set_reduced_motion(still.matches);
  still.addEventListener("change", motion);
  motion();

  const at = (e) => {
    const r = canvas.getBoundingClientRect();
    return [((e.clientX - r.left) / r.width) * W, ((e.clientY - r.top) / r.height) * H];
  };
  const leave = () => {
    mod.curtain_pointer(-1, -1);
    host.classList.remove("is-over");
  };
  let named = "";
  host.addEventListener("pointermove", (e) => {
    const p = at(e);
    mod.curtain_pointer(...p);
    host.classList.toggle("is-over", !!mod.curtain_hit(...p));
  });
  host.addEventListener("pointerleave", (e) => {
    if (e.pointerType === "mouse") leave();
  });
  host.addEventListener("click", (e) => {
    const p = at(e);
    const id = mod.curtain_hit(...p);
    const touch = e.pointerType !== "mouse";
    mod.curtain_pointer(...p);
    if (!id) {
      named = "";
      if (touch) leave();
    } else if (touch && named !== id) named = id;
    else {
      named = "";
      window.open(`${GAMES}#${id}`, "_blank", "noopener");
    }
  });
  host.classList.add("is-live");
}
