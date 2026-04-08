// Scriptable: LP Agent Position Tracker (medium widget)
// Widget Parameter examples:
// 1) 9XvkAaTaQWjr4ozZQvB2fyubNfWAdpKutg6XAs3VR1ts
// 2) owner=9Xvk...&title=MEGUMII'S LP TRACKER
// 3) {"owner":"9Xvk...","title":"MY TRACKER","index":0}

const CONFIG = {
  API_KEY: "lpagent_ce67b06135276ce735d7bb347e7a55a4cb46bc52120f0929",
  OWNER: "BCx3BC69VCP1NPx8PyyxCUT41C9hxfqoq1apZbLHhJEu",
  TITLE: "RUST'S LP TRACKER",
  FOOTER_LEFT: "Powered by LP Agent",
  FOOTER_RIGHT: "@0xRust",
  REFRESH_MINUTES: 5,
  BG_IMAGE_URL:
    "https://images.unsplash.com/photo-1502134249126-9f3755a50d78?auto=format&fit=crop&w=1400&q=60",
  OPEN_URL: "https://lpagent.io/",
};

const ENDPOINT = "https://api.lpagent.io/open-api/v1/lp-positions/opening";
const fm = FileManager.local();
const cacheDir = fm.joinPath(fm.documentsDirectory(), "lpagent-cache");
if (!fm.fileExists(cacheDir)) fm.createDirectory(cacheDir, true);

function n(val, fallback = 0) {
  const x = Number(val);
  return Number.isFinite(x) ? x : fallback;
}

function currency(val, digits = 0) {
  return "$" + n(val).toLocaleString("en-US", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
}

function shortNum(val, digits = 2) {
  return n(val).toLocaleString("en-US", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
}

function trimMiddle(s, left = 4, right = 4) {
  if (!s || s.length <= left + right + 3) return s || "";
  return s.slice(0, left) + "..." + s.slice(-right);
}

function parseParam(input) {
  const defaults = {
    owner: CONFIG.OWNER,
    title: CONFIG.TITLE,
    index: null,
  };

  if (!input || !String(input).trim()) return defaults;
  const raw = String(input).trim();

  if (raw.startsWith("{") && raw.endsWith("}")) {
    try {
      const obj = JSON.parse(raw);
      return {
        owner: obj.owner || defaults.owner,
        title: obj.title || defaults.title,
        index: Number.isInteger(obj.index) ? obj.index : null,
      };
    } catch (_) {
      return defaults;
    }
  }

  if (raw.includes("=") && raw.includes("&")) {
    const out = { ...defaults };
    const parts = raw.split("&");
    for (const p of parts) {
      const [k, v] = p.split("=");
      if (!k) continue;
      const key = decodeURIComponent(k).trim().toLowerCase();
      const value = decodeURIComponent(v || "").trim();
      if (key === "owner" && value) out.owner = value;
      if (key === "title" && value) out.title = value;
      if (key === "index") {
        const idx = parseInt(value, 10);
        if (Number.isInteger(idx)) out.index = idx;
      }
    }
    return out;
  }

  return {
    owner: raw,
    title: defaults.title,
    index: null,
  };
}

function safeFileName(owner) {
  return owner.replace(/[^a-zA-Z0-9_-]/g, "_").slice(0, 80);
}

function normalizePosition(pos) {
  const token0 = pos.tokenName0 || pos.token0Info?.token_symbol || "TOKEN0";
  const token1 = pos.tokenName1 || pos.token1Info?.token_symbol || "TOKEN1";

  const priceRange = Array.isArray(pos.priceRange) ? pos.priceRange : [0, 1, 0];
  const minPrice = n(priceRange[0]);
  const maxPrice = n(priceRange[1], minPrice + 1);
  const curPrice = n(priceRange[2]);

  return {
    pair: `${token0}/${token1}`,
    inRange: !!pos.inRange,
    pnl: n(pos.pnl?.value, n(pos.value) - n(pos.inputValue)),
    deposit: n(pos.inputValue),
    value: n(pos.value),
    minPrice,
    maxPrice,
    curPrice,
    logo0: pos.logo0 || pos.token0Info?.logo || "",
    logo1: pos.logo1 || pos.token1Info?.logo || "",
  };
}

function mapData(payload, owner, fixedIndex) {
  const list = Array.isArray(payload?.data) ? payload.data : [];
  const sorted = [...list].sort((a, b) => n(b?.value) - n(a?.value));
  const items = sorted.map(normalizePosition);

  const totalDeposit = items.reduce((acc, x) => acc + n(x.deposit), 0);
  const totalPnl = items.reduce((acc, x) => acc + n(x.pnl), 0);
  const count = n(payload?.count, items.length);

  const rotateBy = Math.max(1, CONFIG.REFRESH_MINUTES) * 60 * 1000;
  const autoIndex = Math.floor(Date.now() / rotateBy);
  const idxRaw = fixedIndex === null ? autoIndex : fixedIndex;
  const idx = items.length ? ((idxRaw % items.length) + items.length) % items.length : 0;

  const selected =
    items[idx] ||
    {
      pair: "N/A",
      inRange: false,
      pnl: 0,
      deposit: 0,
      value: 0,
      minPrice: 0,
      maxPrice: 1,
      curPrice: 0,
      logo0: "",
      logo1: "",
    };

  const top3 = items.slice(0, 3).map((x) => ({
    pair: x.pair,
    pnl: x.pnl,
  }));

  return {
    owner,
    count,
    totalDeposit,
    totalPnl,
    selectedIndex: idx,
    selected,
    top3,
    time: new Date(),
  };
}

async function fetchPayload(owner) {
  const cacheFile = fm.joinPath(cacheDir, `opening-position-${safeFileName(owner)}.json`);

  const req = new Request(`${ENDPOINT}?owner=${encodeURIComponent(owner)}`);
  req.method = "GET";
  req.headers = {
    "x-api-key": CONFIG.API_KEY,
  };
  req.timeoutInterval = 15;

  try {
    const json = await req.loadJSON();
    if (json?.status !== "success") throw new Error("API status not success");
    fm.writeString(cacheFile, JSON.stringify(json));
    return json;
  } catch (e) {
    if (fm.fileExists(cacheFile)) {
      const txt = fm.readString(cacheFile);
      return JSON.parse(txt);
    }
    throw e;
  }
}

async function maybeLoadImage(url) {
  if (!url) return null;
  try {
    return await new Request(url).loadImage();
  } catch (_) {
    return null;
  }
}

function buildProgressBar(progress, width = 440, height = 24) {
  const p = Math.max(0, Math.min(1, progress));
  const ctx = new DrawContext();
  ctx.size = new Size(width, height);
  ctx.opaque = false;
  ctx.respectScreenScale = true;

  const edgePadding = 18;
  const trackHeight = 8;
  const trackRect = new Rect(
    edgePadding,
    height / 2 - trackHeight / 2,
    Math.max(1, width - edgePadding * 2),
    trackHeight
  );
  ctx.setFillColor(new Color("#9BA3B3", 0.35));
  const trackPath = new Path();
  trackPath.addRoundedRect(trackRect, 5, 5);
  ctx.addPath(trackPath);
  ctx.fillPath();

  const travel = trackRect.width;
  const x = Math.round(trackRect.x + travel * p);

  // Green indicator with white outer ring.
  ctx.setFillColor(new Color("#FFFFFF", 0.98));
  ctx.fillEllipse(new Rect(x - 11, height / 2 - 11, 22, 22));
  ctx.setFillColor(new Color("#21E47A", 1));
  ctx.fillEllipse(new Rect(x - 7, height / 2 - 7, 14, 14));

  return ctx.getImage();
}

function addPill(parent, text, color = "#F5F7FF", bg = "#A2ACC0", alpha = 0.2) {
  const pill = parent.addStack();
  pill.setPadding(4, 10, 4, 10);
  pill.backgroundColor = new Color(bg, alpha);
  pill.cornerRadius = 10;
  const t = pill.addText(text);
  t.textColor = new Color(color, 0.95);
  t.font = Font.semiboldSystemFont(11);
}

function formatClock(d) {
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  return `${hh}:${mm}`;
}

function top3Text(top3) {
  if (!top3.length) return "Top3: N/A";
  return (
    "Top3 " +
    top3
      .map((x) => `${x.pair} ${x.pnl >= 0 ? "+" : ""}${currency(x.pnl, 0)}`)
      .join(" | ")
  );
}

async function buildWidget(view, runtimeTitle) {
  const w = new ListWidget();
  w.setPadding(12, 12, 12, 12);
  w.url = CONFIG.OPEN_URL;

  const bgImg = await maybeLoadImage(CONFIG.BG_IMAGE_URL);
  if (bgImg) w.backgroundImage = bgImg;

  if (!w.backgroundImage) {
    const g = new LinearGradient();
    g.locations = [0, 1];
    g.colors = [new Color("#1F2738", 0.96), new Color("#121827", 0.95)];
    w.backgroundGradient = g;
  }

  const overlay = w.addStack();
  overlay.layoutVertically();
  overlay.backgroundColor = new Color("#0B1020", 0.44);
  overlay.cornerRadius = 18;
  overlay.setPadding(11, 12, 11, 12);

  const title = overlay.addText(runtimeTitle || CONFIG.TITLE);
  title.textColor = Color.white();
  title.font = Font.heavySystemFont(13);

  overlay.addSpacer(4);

  const top3Row = overlay.addText(top3Text(view.top3));
  top3Row.textColor = new Color("#E9EDF8", 0.8);
  top3Row.font = Font.mediumSystemFont(8);
  top3Row.lineLimit = 1;

  overlay.addSpacer(6);

  const row = overlay.addStack();
  row.layoutHorizontally();
  addPill(row, `Positions : ${view.count}`);
  row.addSpacer(8);
  addPill(row, `Deposit : ${currency(view.totalDeposit, 0)}`);
  row.addSpacer();

  const totalPnl = row.addText(`PNL ${view.totalPnl >= 0 ? "+" : ""}${currency(view.totalPnl, 2)}`);
  totalPnl.textColor = view.totalPnl >= 0 ? new Color("#36F08A") : new Color("#FF5D6E");
  totalPnl.font = Font.boldSystemFont(11);

  overlay.addSpacer(6);

  const panel = overlay.addStack();
  panel.layoutVertically();
  panel.setPadding(8, 9, 7, 9);
  panel.backgroundColor = new Color("#0E1830", 0.56);
  panel.cornerRadius = 14;

  const head = panel.addStack();
  head.centerAlignContent();

  const iconWrap = head.addStack();
  iconWrap.centerAlignContent();
  const logo0 = await maybeLoadImage(view.selected.logo0);
  const logo1 = await maybeLoadImage(view.selected.logo1);
  if (logo0) {
    const i0 = iconWrap.addImage(logo0);
    i0.imageSize = new Size(22, 22);
    i0.cornerRadius = 11;
  }
  iconWrap.addSpacer(6);
  if (logo1) {
    const i1 = iconWrap.addImage(logo1);
    i1.imageSize = new Size(22, 22);
    i1.cornerRadius = 11;
  }

  head.addSpacer(8);
  const pair = head.addText(view.selected.pair);
  pair.textColor = Color.white();
  pair.font = Font.boldSystemFont(18);
  head.addSpacer();

  const state = head.addText(`${view.selected.inRange ? "● In Range" : "● Out Of Range"}`);
  state.textColor = view.selected.inRange ? new Color("#31EA81") : new Color("#FF5D6E");
  state.font = Font.semiboldSystemFont(10);

  panel.addSpacer(4);

  const r = view.selected.maxPrice - view.selected.minPrice;
  const progress = r <= 0 ? 0 : (view.selected.curPrice - view.selected.minPrice) / r;

  const bar = panel.addImage(buildProgressBar(progress));
  bar.imageSize = new Size(236, 14);
  bar.centerAlignImage();

  panel.addSpacer(1);
  const labels = panel.addStack();
  labels.setPadding(0, 4, 0, 4);
  const left = labels.addText(shortNum(view.selected.minPrice, 2));
  left.textColor = new Color("#D8DEED", 0.75);
  left.font = Font.mediumSystemFont(8);
  labels.addSpacer();

  const center = labels.addText(
    `${view.selectedIndex + 1}/${Math.max(1, view.count)}  ${view.selected.pnl >= 0 ? "+" : ""}${currency(view.selected.pnl, 2)}`
  );
  center.textColor = view.selected.pnl >= 0 ? new Color("#7BF6AE") : new Color("#FF8692");
  center.font = Font.semiboldSystemFont(8);
  labels.addSpacer();

  const right = labels.addText(shortNum(view.selected.maxPrice, 2));
  right.textColor = new Color("#D8DEED", 0.75);
  right.font = Font.mediumSystemFont(8);

  overlay.addSpacer(6);

  const footer = overlay.addStack();
  const leftFoot = footer.addText(`${CONFIG.FOOTER_LEFT}  ${trimMiddle(view.owner, 5, 4)}`);
  leftFoot.textColor = new Color("#D8DEED", 0.55);
  leftFoot.font = Font.mediumSystemFont(8);
  leftFoot.lineLimit = 1;
  footer.addSpacer();

  const rightFoot = footer.addText(`${formatClock(view.time)}  ${CONFIG.FOOTER_RIGHT}`);
  rightFoot.textColor = new Color("#D8DEED", 0.55);
  rightFoot.font = Font.mediumSystemFont(8);
  rightFoot.lineLimit = 1;

  w.refreshAfterDate = new Date(Date.now() + CONFIG.REFRESH_MINUTES * 60 * 1000);
  return w;
}

async function main() {
  const runtime = parseParam(args.widgetParameter);
  const payload = await fetchPayload(runtime.owner);
  const view = mapData(payload, runtime.owner, runtime.index);
  const widget = await buildWidget(view, runtime.title);

  if (config.runsInWidget) {
    Script.setWidget(widget);
  } else {
    await widget.presentMedium();
  }

  Script.complete();
}

await main();
