import { addClubCrest, refreshClubCrests, renderClubCrest, updateCrestStyles } from "./club_crests.js";
import { submitResult, retryResults } from "./official_results.js";
import {
  ClassicFifa3DEngine,
  QUALITY_LEVELS,
  CAMERA_LABELS,
  WEATHER_LABELS,
  resolveMatchKits,
} from "./engine3d.js";

import {
  BTN_PASS, BTN_SHOOT, BTN_LOB, BTN_THROUGH,
  PHYSICAL_BINDABLE_INPUTS,
  CONTROL_PRESETS,
  ATTACK_ACTION_META,
  DEFENSE_ACTION_META,
  createDefaultControlProfile,
  sanitizeControlProfile,
  profileToCanonical,
  applyPresetToProfile,
  rebindProfileAction,
  encodeControlSettingsReserved,
  autoSwitchCodeFromName,
  glyphFor,
  buildPromptEntries,
  mapPhysicalToSimInput as mapPhysicalToSimInputPure,
  createContextPassLatch,
  applyContextPassLatch,
  shapeStick,
} from "./control_profile.js";

// InputFrame BTN_* bitmasks (must match sim/psfc-sim/src/input.rs) are defined in ./control_profile.js.
// =========================================================================
// ACTION-BASED INPUT ABSTRACTION LAYER (FIFA 10–12 PRESETS & SERIALIZATION)
// Pure profile / preset / glyph / Layer-2 mapping code lives in ./control_profile.js
// (node-testable: static/tests/control_profile.test.mjs). On-disk form is the
// canonical snake_case schema shared/schemas/control_profile.schema.json.
// =========================================================================

const CONTROL_PROFILE_STORAGE_KEY = "psfc_control_profile_v2";

const PHASE_LABELS = {
  0: "KICK OFF",
  1: "OPEN PLAY",
  2: "THROW-IN",
  3: "CORNER KICK",
  4: "GOAL KICK",
  5: "FREE KICK",
  6: "PENALTY KICK",
  10: "GOAL!",
  11: "HALF-TIME",
  12: "FULL-TIME",
};

const CLUB_ORDER = [
  "arsenal",
  "brighton",
  "man-city",
  "bournemouth",
  "liverpool",
  "leeds",
  "everton",
  "chelsea",
  "tottenham",
  "brentford",
  "aston-villa",
  "newcastle",
  "coventry",
  "hull",
  "fulham",
  "ipswich",
  "nottm-forest",
  "sunderland",
  "man-utd",
  "crystal-palace",
];
const SIDE_MODES = [
  { id: "home_vs_cpu", label: "P1 HOME vs CPU" },
  { id: "away_vs_cpu", label: "CPU vs P1 AWAY" },
  { id: "local_2p", label: "2P LOCAL COUCH" },
  { id: "cpu_vs_cpu", label: "CPU vs CPU SPECTATE" },
];
const FORMAT_OPTIONS = [
  { id: "5v5", label: "5v5 ARENA (4 + GK)" },
  { id: "11v11", label: "11v11 FULL STADIUM" },
];
const DURATION_OPTIONS = [
  { ticks: 3600, label: "1 MIN HALVES" },
  { ticks: 7200, label: "2 MIN HALVES" },
  { ticks: 14400, label: "4 MIN HALVES" },
  { ticks: 1800, label: "30 SEC QUICK" },
];
// FIFA 10-12's five CPU difficulty levels. `name` is the sim's `CpuDifficulty` variant (the old
// Easy / Normal / Hard strings still load as Amateur / Professional / WorldClass); `code` matches
// the WASM `decode_controller` controller code (0 = Human).
const DIFF_OPTIONS = [
  { code: 1, name: "Amateur", label: "AMATEUR" },
  { code: 2, name: "SemiPro", label: "SEMI-PRO" },
  { code: 3, name: "Professional", label: "PROFESSIONAL" },
  { code: 4, name: "WorldClass", label: "WORLD CLASS" },
  { code: 5, name: "Legendary", label: "LEGENDARY" },
];
const AUTO_SWITCH_STORAGE_KEY = "psfc_auto_switch_mode_v1";
const AUTO_SWITCH_OPTIONS = [
  { code: 0, name: "auto", short: "AUTO", label: "AUTO (ALL BALLS)" },
  { code: 1, name: "air_balls", short: "AIR", label: "AIR BALLS" },
  { code: 2, name: "manual", short: "MANUAL", label: "MANUAL" },
];

// Normalized (x%, y%) coordinates on the vertical 2D tactical pitch board (bottom = own goal, top = opponent goal)
const FORMATION_COORDS_5V5 = {
  "1-2-1": [
    [50, 86], // GK
    [50, 66], // Pivot Defender
    [23, 44], // Left Wing
    [77, 44], // Right Wing
    [50, 21], // Striker
  ],
  "2-2": [
    [50, 86], // GK
    [28, 64], // Left Back
    [72, 64], // Right Back
    [28, 28], // Left Forward
    [72, 28], // Right Forward
  ],
  "1-1-2": [
    [50, 86], // GK
    [50, 68], // Sweeper
    [50, 47], // Playmaker
    [27, 22], // Left Striker
    [73, 22], // Right Striker
  ],
};

const DEFAULT_WORLD_ID = "world-prem-2026";
const DEFAULT_CUP_ID = "comp-facup-2026";
const REPLAY_CAPACITY = 360;

// --- Spatial Stereo WebAudio Console & Stadium Sound Engine ---

const GameAudio = (() => {
  let audioCtx = null;
  let enabled = true;
  let ambienceGain = null;
  let ambienceWanted = false;

  function ensureCtx() {
    if (!enabled) return null;
    if (!audioCtx) {
      const Ctor = window.AudioContext || window.webkitAudioContext;
      if (!Ctor) return null;
      audioCtx = new Ctor();
    }
    if (audioCtx.state === "suspended") {
      audioCtx.resume().catch(() => {});
    }
    if (ambienceWanted && !ambienceGain && audioCtx.state === "running") {
      startAmbienceBed(audioCtx);
    }
    return audioCtx;
  }

  function connectSpatial(ac, node, pan = 0) {
    if (ac.createStereoPanner) {
      const panner = ac.createStereoPanner();
      panner.pan.setValueAtTime(Math.max(-0.78, Math.min(0.78, pan)), ac.currentTime);
      node.connect(panner).connect(ac.destination);
    } else {
      node.connect(ac.destination);
    }
  }

  function startAmbienceBed(ac) {
    if (ambienceGain) return;
    const dur = 3.0;
    const bufSize = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, bufSize, ac.sampleRate);
    const ch = buf.getChannelData(0);
    let last = 0;
    for (let i = 0; i < bufSize; i++) {
      const w = Math.random() * 2 - 1;
      last = (last + 0.03 * w) / 1.03;
      const seam = Math.sin((i / bufSize) * Math.PI);
      ch[i] = last * (0.7 + 0.3 * seam) * 2.2;
    }
    const src = ac.createBufferSource();
    src.buffer = buf;
    src.loop = true;
    const lp = ac.createBiquadFilter();
    lp.type = "bandpass";
    lp.frequency.setValueAtTime(420, ac.currentTime);
    lp.Q.setValueAtTime(0.65, ac.currentTime);
    ambienceGain = ac.createGain();
    ambienceGain.gain.setValueAtTime(enabled && ambienceWanted ? 0.028 : 0.0, ac.currentTime);
    src.connect(lp).connect(ambienceGain).connect(ac.destination);
    src.start();
  }

  function setMatchAmbience(active) {
    ambienceWanted = Boolean(active);
    if (audioCtx && ambienceGain) {
      ambienceGain.gain.setTargetAtTime(enabled && ambienceWanted ? 0.028 : 0.0, audioCtx.currentTime, 0.25);
    } else if (ambienceWanted && audioCtx && audioCtx.state === "running") {
      startAmbienceBed(audioCtx);
    }
  }

  function uiTick(freq = 520) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    const gain = ac.createGain();
    osc.type = "triangle";
    osc.frequency.setValueAtTime(freq, now);
    osc.frequency.exponentialRampToValueAtTime(freq * 1.25, now + 0.04);
    gain.gain.setValueAtTime(0.06, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.045);
    osc.connect(gain).connect(ac.destination);
    osc.start(now);
    osc.stop(now + 0.05);
  }

  function uiConfirm() {
    uiTick(660);
    setTimeout(() => uiTick(880), 45);
  }

  function playKick(power = 0.65, pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    const gain = ac.createGain();
    osc.type = "triangle";
    osc.frequency.setValueAtTime(142 + power * 52, now);
    osc.frequency.exponentialRampToValueAtTime(38, now + 0.095);
    gain.gain.setValueAtTime(0.21 * Math.min(1.25, power + 0.35), now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.1);
    osc.connect(gain);
    connectSpatial(ac, gain, pan);
    osc.start(now);
    osc.stop(now + 0.105);
  }

  function playWhistle(longBlast = false, pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    const dur = longBlast ? 0.42 : 0.18;
    for (const freq of [2780, 2945]) {
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, now);
      osc.frequency.linearRampToValueAtTime(freq - 55, now + dur);
      gain.gain.setValueAtTime(0.055, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + dur);
      osc.connect(gain);
      connectSpatial(ac, gain, pan * 0.4);
      osc.start(now);
      osc.stop(now + dur + 0.01);
    }
  }

  function playSaveSlap(pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    const gain = ac.createGain();
    osc.type = "square";
    osc.frequency.setValueAtTime(320, now);
    osc.frequency.exponentialRampToValueAtTime(86, now + 0.08);
    gain.gain.setValueAtTime(0.115, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.085);
    osc.connect(gain);
    connectSpatial(ac, gain, pan);
    osc.start(now);
    osc.stop(now + 0.09);
  }

  function playWoodworkClang(pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    for (const [freq, amp, dur] of [
      [780, 0.12, 0.26],
      [1290, 0.075, 0.19],
    ]) {
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(freq, now);
      osc.frequency.exponentialRampToValueAtTime(freq * 0.94, now + dur);
      gain.gain.setValueAtTime(amp, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + dur);
      osc.connect(gain);
      connectSpatial(ac, gain, pan);
      osc.start(now);
      osc.stop(now + dur + 0.01);
    }
  }

  function playNetSwish(pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    const now = ac.currentTime;
    const dur = 0.22;
    const len = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const ch = buf.getChannelData(0);
    for (let i = 0; i < len; i++) ch[i] = (Math.random() * 2 - 1) * (1 - i / len);
    const src = ac.createBufferSource();
    src.buffer = buf;
    const bp = ac.createBiquadFilter();
    bp.type = "bandpass";
    bp.frequency.setValueAtTime(2100, now);
    bp.Q.setValueAtTime(1.4, now);
    const gain = ac.createGain();
    gain.gain.setValueAtTime(0.14, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + dur);
    src.connect(bp).connect(gain);
    connectSpatial(ac, gain, pan);
    src.start(now);
  }

  function playGoalCrowdRoar(pan = 0) {
    const ac = ensureCtx();
    if (!ac) return;
    playNetSwish(pan);
    const now = ac.currentTime;
    const dur = 1.55;
    const bufSize = Math.floor(ac.sampleRate * dur);
    const buf = ac.createBuffer(1, bufSize, ac.sampleRate);
    const ch = buf.getChannelData(0);
    let last = 0;
    for (let i = 0; i < bufSize; i++) {
      const white = Math.random() * 2 - 1;
      last = (last + 0.06 * white) / 1.06;
      ch[i] = last * 3.1;
    }
    const src = ac.createBufferSource();
    src.buffer = buf;
    const filter = ac.createBiquadFilter();
    filter.type = "bandpass";
    filter.frequency.setValueAtTime(650, now);
    filter.Q.setValueAtTime(0.85, now);
    const gain = ac.createGain();
    gain.gain.setValueAtTime(0.01, now);
    gain.gain.linearRampToValueAtTime(0.25, now + 0.18);
    gain.gain.exponentialRampToValueAtTime(0.002, now + dur);
    src.connect(filter).connect(gain).connect(ac.destination);
    src.start(now);
  }

  function toggle() {
    enabled = !enabled;
    if (audioCtx && ambienceGain) {
      ambienceGain.gain.setTargetAtTime(enabled && ambienceWanted ? 0.028 : 0.0, audioCtx.currentTime, 0.15);
    }
    return enabled;
  }

  return {
    ensureCtx,
    setMatchAmbience,
    uiTick,
    uiConfirm,
    playKick,
    playWhistle,
    playSaveSlap,
    playWoodworkClang,
    playGoalCrowdRoar,
    toggle,
  };
})();

// --- Application State ---

const canvas = document.getElementById("pitch-canvas");
const radarCanvas = document.getElementById("radar-canvas");
const radarCtx = radarCanvas.getContext("2d");
const engine3d = new ClassicFifa3DEngine(canvas);

const enc = new TextEncoder();
const dec = new TextDecoder();

let wasm = null;
let currentScreen = "title"; // "title" | "menu" | "prematch" | "squad" | "season" | "controllers" | "match"
let previousScreen = "menu";
let focusedBladeIdx = 0;

let activeWorldId = DEFAULT_WORLD_ID;
let activeCompFilter = "all";
let latestOverview = null;
let feedStatus = null;
let feedRequest = null;
let seasonReads = new AbortController();
let seasonTimer;
let overviewRevision = 0;
let currentSnapshot = null;
let isAttractMatch = true;
let matchSessionSeq = 0;
let attractRestartInFlight = false;

// Match setup selections (Pre-Match Screen)
let pmHomeClub = "man-utd";
let pmAwayClub = "arsenal";
let pmSideIdx = 0; // 0 = P1 Home vs CPU, 1 = CPU vs P1 Away, 2 = 2P Couch, 3 = CPU Spectate
let pmFmtIdx = 0; // 0 = 5v5, 1 = 11v11
let pmDurIdx = 1; // 2 min default
let pmDiffIdx = 2; // Professional
// Shipped control defaults, revision 2: FIFA 11/12's Auto Switching "Air Balls" with Move
// Assistance "None" (revision 1 shipped "Auto" with "Low", which moved control to another player on
// every opponent pass).
const CONTROL_DEFAULTS_REV_KEY = "psfc_control_defaults_rev";
const CONTROL_DEFAULTS_REV = "2";
let controlDefaultsMoved = false;
// Local preference shared by both seats. Replay frames carry the effective speed.
let fastCharge = false;
try { fastCharge = localStorage.getItem("psfc_fast_charge") === "1"; } catch {}
function setFastCharge(enabled) {
  fastCharge = enabled;
  try { localStorage.setItem("psfc_fast_charge", enabled ? "1" : "0"); } catch {}
}

let controlProfile = (() => {
  let firstRunOnThisRev = false;
  try {
    firstRunOnThisRev = localStorage.getItem(CONTROL_DEFAULTS_REV_KEY) !== CONTROL_DEFAULTS_REV;
    if (firstRunOnThisRev) localStorage.setItem(CONTROL_DEFAULTS_REV_KEY, CONTROL_DEFAULTS_REV);
    const raw = localStorage.getItem(CONTROL_PROFILE_STORAGE_KEY);
    if (raw) {
      const stored = sanitizeControlProfile(JSON.parse(raw));
      // Once: a stored profile still on the old shipped pair moves to the new one. Any other
      // stored choice is the player's own and is left alone.
      if (firstRunOnThisRev && stored.autoSwitch === "auto" && stored.autoSwitchMoveAssist === "low") {
        stored.autoSwitch = "air_balls";
        stored.autoSwitchMoveAssist = "none";
        controlDefaultsMoved = true;
      }
      return stored;
    }
  } catch (_e) {}
  const def = createDefaultControlProfile("classic");
  try {
    const legacySw = parseInt(localStorage.getItem(AUTO_SWITCH_STORAGE_KEY) || "", 10);
    if (!firstRunOnThisRev) {
      if (legacySw === 0) def.autoSwitch = "auto";
      else if (legacySw === 2) def.autoSwitch = "manual";
    } else if (legacySw === 2) def.autoSwitch = "manual";
  } catch (_e) {}
  return def;
})();
let autoSwitchIdx = autoSwitchCodeFromName(controlProfile.autoSwitch);
let pendingOfficialFixture = null; // Set when entering Pre-Match from an Official Parallel Fixture!

// Live match & deterministic command/substitution queue state (`InputFrame.reserved` FIFO per side)
let activeOfficialSession = null;
let paused = false;
let fulltimeShown = false;
let goalBannerTicks = 0;
let lastShootoutScore = null;
let homePossTicks = 1;
let awayPossTicks = 1;
let lastKnownOwnerSide = -1;
let matchEventsLog = [];
let queuedReservedQueue = [[], []]; // Queued 16-bit `reserved` commands (settings sync 0x4000 or subs 0x8000) per side
let subsUsedCount = [0, 0];
let subsSide = 0;
let subsArmedSlot = null;
let rebindState = null; // { context: "attack"|"defense", actionKey, label, waitingRelease }

// Two-Button context pass resolver latch per side (0 = Home, 1 = Away)
const contextPassLatches = [createContextPassLatch(), createContextPassLatch()];
// Last device the primary human touched ("keyboard" | "pad") — drives HUD prompt glyph family
let lastPrimaryInputKind = "keyboard";
let lastPrimaryPadIndex = 0;

// Keep the small set of attack, defence and corner rows for this profile.
// Possession can flip several times while challenging for a loose ball.
const hudPromptRows = new Map();

let controlRevision = 0;
function saveControlProfile() {
  controlRevision++;
  hudPromptRows.clear();
  try {
    // Persist the canonical snake_case schema form (sanitizeControlProfile reads both spellings)
    localStorage.setItem(CONTROL_PROFILE_STORAGE_KEY, JSON.stringify(profileToCanonical(controlProfile)));
    localStorage.setItem(AUTO_SWITCH_STORAGE_KEY, String(autoSwitchCodeFromName(controlProfile.autoSwitch)));
  } catch (_e) {}
}
if (controlDefaultsMoved) saveControlProfile();

/** Canonical (snake_case, schema v2) profile JSON text. */
function exportControlProfileJson() {
  return JSON.stringify(profileToCanonical(controlProfile), null, 2);
}

/**
 * Loads a profile JSON (canonical snake_case or legacy camelCase) straight into gameplay and UI:
 * persists it, queues a 0x4000 ControlSettings sync frame and refreshes every prompt. Throws on bad JSON.
 */
function importControlProfileJson(text) {
  const parsed = typeof text === "string" ? JSON.parse(text) : text;
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("not a profile object");
  // Accept a full cartridge `preferences.controller_mapping` object too
  const src = parsed.control_profile || parsed.fifa_profile || parsed;
  controlProfile = sanitizeControlProfile(src);
  for (const latch of contextPassLatches) latch.bit = 0;
  saveControlProfile();
  enqueueControlSettingsSync();
  syncControlSettingsUi();
  hudPromptCacheKey = "";
  return controlProfile;
}

function enqueueControlSettingsSync() {
  const word = encodeControlSettingsReserved(controlProfile);
  const sideMode = SIDE_MODES[pmSideIdx]?.id || "home_vs_cpu";
  const humanSides = [
    sideMode === "home_vs_cpu" || sideMode === "local_2p",
    sideMode === "away_vs_cpu" || sideMode === "local_2p",
  ];
  // Coalesce any pending older settings sync in queue while preserving substitutions (Human sides only!)
  for (let s = 0; s < 2; s++) {
    queuedReservedQueue[s] = queuedReservedQueue[s].filter((w) => (w & 0xc000) !== 0x4000);
    if (humanSides[s]) {
      queuedReservedQueue[s].push(word);
    }
  }
}

// Instant Replay Theater
// Keep one copy per replay slot. The oldest slot is always well outside
// the previous/current pair used for interpolation when we recycle it.
const replayBuffer = [];
let replayCount = 0;
let replayHead = 0;
function prepareReplayBuffer(length) {
  if (replayBuffer[0]?.length === length) return;
  // Allocate one contiguous block at match setup, including the views.
  // Only slots written in the current match are eligible for playback.
  const words = new Int32Array(REPLAY_CAPACITY * length);
  for (let i = 0; i < REPLAY_CAPACITY; i++) {
    replayBuffer[i] = words.subarray(i * length, (i + 1) * length);
  }
  replayCount = replayHead = 0;
}
function recordReplayFrame(words) {
  const frame = replayBuffer[(replayHead + replayCount) % REPLAY_CAPACITY];
  frame.set(words);
  if (replayCount < REPLAY_CAPACITY) replayCount++;
  else replayHead = (replayHead + 1) % REPLAY_CAPACITY;
  return frame;
}
function replayFrame(index) {
  return replayBuffer[(replayHead + index) % REPLAY_CAPACITY];
}
let replayActive = false;
let replayCursor = 0.0;
let replaySeek = false;
let replayCamIdx = 0;
const REPLAY_RATE = 0.5;
const REPLAY_CAM_MODES = ["orbit", "closeup", "broadcast"];
const REPLAY_CAM_LABELS = {
  orbit: "CAM: ORBIT 360°",
  closeup: "CAM: ACTION CLOSE",
  broadcast: "CAM: TV REPLAY",
};

// Squad Builder state
let activeSquadClub = "man-utd";
let swapArmedStarterId = null;
const draftLineups = {};

// Cartridge state
let latestSyncedEnvelope = null;

// Input tracking
const keysDown = new Set();
let prevPadNavTick = 0;
let prevStartBtn = false;

// --- WASM Helpers ---

function wasmReadText() {
  if (!wasm) return "";
  const ptr = wasm.wasm_output_ptr();
  const len = wasm.wasm_output_len();
  return dec.decode(new Uint8Array(wasm.memory.buffer, ptr, len));
}

function wasmWriteInputText(str) {
  const bytes = enc.encode(str);
  const ptr = wasm.wasm_prepare_input_buf(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
}

let packedView;
function readPackedState() {
  if (!wasm) return null;
  const count = wasm.sim_pack_render_state();
  if (!count) return null;
  const ptr = wasm.wasm_packed_state_ptr();
  // A simulation step may grow WASM memory or move the packed buffer.
  // Replay frames own their copies, this view only survives until the next pack.
  if (packedView?.buffer !== wasm.memory.buffer || packedView.byteOffset !== ptr || packedView.length !== count) {
    packedView = new Int32Array(wasm.memory.buffer, ptr, count);
  }
  return packedView;
}

// --- Screen Router ---

const SCREEN_TITLES = {
  menu: "MAIN MENU",
  prematch: "MATCH SETUP & SELECT SIDES",
  squad: "TEAM MANAGEMENT (11 → 5)",
  season: "PARALLEL SEASON HUB",
  controllers: "CONTROLLERS & PROFILE CARTRIDGE",
};

function navigateTo(screen) {
  if (screen !== currentScreen && kickoffRequest) {
    kickoffRequest.abort();
    kickoffRequest = null;
    document.getElementById("btn-pm-kickoff").disabled = false;
  }
  if (screen !== "controllers" && calibState) {
    calibState = null;
    const banner = document.getElementById("pad-calib-banner");
    if (banner) banner.hidden = true;
  }
  if (currentScreen !== screen && currentScreen !== "match" && currentScreen !== "title") {
    previousScreen = currentScreen;
  }
  if (currentScreen === "match" && screen !== "match") resetMatchKeys();
  if (screen === "match") {
    // Stop pending menu downloads and invalidate any completed response
    // still waiting to render. Official match submissions use separate requests.
    overviewRevision++;
    seasonReads.abort();
    seasonReads = new AbortController();
    feedRequest = null;
  }
  currentScreen = screen;

  document.querySelectorAll(".game-screen").forEach((el) => {
    const match = el.getAttribute("data-screen") === screen;
    el.hidden = !match;
    el.classList.toggle("active", match);
  });

  const topbar = document.getElementById("console-topbar");
  clearTimeout(seasonTimer);
  if (screen === "season" || screen === "menu") {
    refreshLiveSeason();
    recoverOfficialResults();
  }
  refreshFootball();

  const showTopbar = screen !== "title" && screen !== "match";
  topbar.hidden = !showTopbar;
  if (showTopbar) {
    document.getElementById("ct-screen-title").textContent = SCREEN_TITLES[screen] || "PARALLEL SEASON FC";
  }

  document.body.classList.toggle("in-live-match", screen === "match");
  document.body.classList.toggle("in-prematch-showcase", screen === "prematch");
  GameAudio.setMatchAmbience(screen === "match");

  if (["menu", "season", "prematch"].includes(screen)) {
    updateCrestStyles(document.documentElement.style);
    const { signal } = seasonReads;
    refreshClubCrests(fetchMenuJson, signal).then(updated => {
      if (!updated || signal.aborted) return;
      updateCrestStyles(document.documentElement.style);
      if (currentScreen === "prematch") {
        for (const [prefix, id] of [["home", pmHomeClub], ["away", pmAwayClub]]) {
          renderClubCrest(document.getElementById(`pm-${prefix}-crest`), id, getClubRosterWithFallback(id)?.short_name || "");
        }
      }
    });
  }
  if (screen === "title" || screen === "menu" || screen === "season" || screen === "controllers") {
    engine3d.setViewMode("attract");
    if (!isAttractMatch) {
      startAttractBackgroundMatch();
    }
  } else if (screen === "prematch") {
    engine3d.setViewMode("showcase");
    renderPreMatchScreen();
  } else if (screen === "squad") {
    engine3d.setViewMode("squad");
    renderSquadBuilder();
  } else if (screen === "match") {
    engine3d.setViewMode("match");
  }
}

// --- Gamepad, SNES 2.4GHz / Bluetooth Retro Pad, WebHID & Keyboard Input ---

const PAD_CUSTOM_MAP_KEY = "psfc_custom_pad_map_v1";
const PAD_PROFILE_STORAGE_KEY = "psfc_pad_profile_v1";

let customPadMap = (() => {
  try {
    const raw = localStorage.getItem(PAD_CUSTOM_MAP_KEY);
    return raw ? JSON.parse(raw) : null;
  } catch (_e) {
    return null;
  }
})();

const webHidPads = [];
const padAxisBaselines = new Map();
const connectedSlots = [];
let framePads = null;
let framePhysical = null;
const padEdges = [];
let autoSwitchedTo2P = false;
let prevSelectBtn = false;
let pmFocusedRowIdx = 0;

// Interactive 12-step Controller Calibration Wizard state
const CALIB_STEPS = [
  { key: "up", label: "Press D-PAD UP" },
  { key: "down", label: "Press D-PAD DOWN" },
  { key: "left", label: "Press D-PAD LEFT" },
  { key: "right", label: "Press D-PAD RIGHT" },
  { key: "south", label: "Press B (BOTTOM · Ground Pass / Tackle)" },
  { key: "east", label: "Press A (RIGHT · Shoot / Back)" },
  { key: "west", label: "Press Y (LEFT · Lob / Slide Tackle)" },
  { key: "north", label: "Press X (TOP · Through Ball)" },
  { key: "l1", label: "Press L SHOULDER (Switch / Finesse)" },
  { key: "r1", label: "Press R SHOULDER (Sprint)" },
  { key: "select", label: "Press SELECT (Skill Move / Replay)" },
  { key: "start", label: "Press START (Kick Off / Pause)" },
];
let calibState = null; // { stepIdx, draft, waitingRelease, restAxes }

function hex4(n) {
  return Number(n || 0).toString(16).padStart(4, "0");
}

function isSnesSignature(idStr, btnCount = 16) {
  const s = String(idStr || "").toLowerCase();
  if (
    s.includes("0079") ||
    s.includes("0810") ||
    s.includes("0583") ||
    s.includes("20bc") ||
    s.includes("snes") ||
    s.includes("super nintendo") ||
    s.includes("sfc") ||
    s.includes("sn30") ||
    s.includes("sf30") ||
    s.includes("retroflag") ||
    s.includes("ibuffalo") ||
    s.includes("2.4g") ||
    s.includes("generic usb joystick")
  ) {
    return true;
  }
  return btnCount > 0 && btnCount <= 11;
}

function classifyGamepadVendor(idStr, btnCount = 16) {
  const s = String(idStr || "").toLowerCase();
  if (isPsfcPadId(s) || s.includes("psfc") || s.includes("rp2040") || s.includes("2e8a")) return "PSFC RP2040 PAD";
  if (isSnesSignature(s, btnCount)) return "SNES RETRO PAD";
  if (s.includes("2dc8") || s.includes("8bitdo")) return "8BITDO PAD";
  if (s.includes("057e") || s.includes("pro controller") || s.includes("nintendo")) return "SWITCH PAD";
  if (s.includes("045e") || s.includes("xbox") || s.includes("xinput")) return "XBOX CONTROLLER";
  if (s.includes("054c") || s.includes("dualsense") || s.includes("dualshock") || s.includes("wireless controller")) {
    return "PLAYSTATION PAD";
  }
  if (s.includes("046d") || s.includes("logitech")) return "LOGITECH PAD";
  return "USB / BT GAMEPAD";
}

function extractGamepadVidPid(idStr) {
  const s = String(idStr || "").toLowerCase();
  let m = s.match(/vendor:\s*([0-9a-f]{1,4})\s+product:\s*([0-9a-f]{1,4})/);
  if (m) return `${m[1].padStart(4, "0")}:${m[2].padStart(4, "0")}`;
  m = s.match(/\b([0-9a-f]{4})[:\-]([0-9a-f]{4})\b/);
  if (m) return `${m[1]}:${m[2]}`;
  return null;
}

function doesBrowserPadMatchWebHid(browserPad, vPad) {
  const bpVidPid = extractGamepadVidPid(browserPad.id);
  if (bpVidPid && vPad._vidPid && vPad._vidPid !== "0000:0000") {
    return bpVidPid === vPad._vidPid;
  }
  const bpName = String(browserPad.id || "").trim().toLowerCase();
  if (vPad._prodName && vPad._prodName.length >= 3) {
    if (bpName.includes(vPad._prodName) || (bpName.length >= 3 && vPad._prodName.includes(bpName))) {
      return true;
    }
  }
  return false;
}

/**
 * Collect all connected browser Gamepads (safely skipping sparse `null` slots on macOS/Safari/Chrome)
 * and append WebHID fallback pads ONLY for receivers not already exposed by `navigator.getGamepads()`.
 * Preserving the browser Gamepad backend whenever present prevents counting one receiver twice, avoids
 * ambiguous slot replacement across identical controllers, and retains full dual-stick / 16-button input.
 */
function getConnectedPads() {
  if (framePads) return framePads;
  const browserPads = [];
  if (navigator.getGamepads) {
    try {
      const rawList = navigator.getGamepads();
      if (rawList) {
        for (let i = 0; i < rawList.length; i++) {
          const p = rawList[i];
          if (p && p.connected) browserPads.push(p);
        }
      }
    } catch (_e) {
      // Ignore transient Gamepad API access error
    }
  }
  if (!webHidPads.length) return browserPads;
  const out = browserPads.slice();
  const consumedBrowserSlots = new Set();
  for (let i = 0; i < webHidPads.length; i++) {
    const vPad = webHidPads[i];
    if (!vPad.connected) continue;
    let matchedSlot = -1;
    if (vPad._vidPid && vPad._vidPid !== "0000:0000") {
      for (let j = 0; j < browserPads.length; j++) {
        if (!consumedBrowserSlots.has(j) && extractGamepadVidPid(browserPads[j].id) === vPad._vidPid) {
          matchedSlot = j;
          break;
        }
      }
    }
    if (matchedSlot < 0) {
      for (let j = 0; j < browserPads.length; j++) {
        if (!consumedBrowserSlots.has(j) && doesBrowserPadMatchWebHid(browserPads[j], vPad)) {
          matchedSlot = j;
          break;
        }
      }
    }
    if (matchedSlot >= 0) {
      consumedBrowserSlots.add(matchedSlot);
    } else {
      out.push(vPad);
    }
  }
  return out;
}

/**
 * PSFC RP2040 pad (firmware v2) WebHID report — 8 bytes, no report ID:
 *   [0..3] int8 LX, LY, RX, RY  ·  [4..5] u16 LE physical buttons (W3C standard order)  ·  [6..7] u16 sequence
 */
function decodePsfcHidReport(vPad, bytes) {
  if (bytes.length < 6) return;
  const s8 = (v) => (v > 127 ? v - 256 : v) / 127;
  vPad.axes = [s8(bytes[0]), s8(bytes[1]), s8(bytes[2]), s8(bytes[3])];
  const bits = bytes[4] | (bytes[5] << 8);
  if (!vPad.buttons || vPad.buttons.length < 16) {
    vPad.buttons = Array.from({ length: 16 }, () => ({ pressed: false, value: 0 }));
  }
  for (let i = 0; i < 16; i++) {
    const on = ((bits >> i) & 1) === 1;
    vPad.buttons[i].pressed = on;
    vPad.buttons[i].value = on ? 1 : 0;
  }
}

function decodeWebHidReport(vPad, bytes) {
  if (!bytes || bytes.length === 0) return;
  if (vPad._vidPid === "1209:f5fc") {
    decodePsfcHidReport(vPad, bytes);
    return;
  }
  if (bytes.length >= 7 && (bytes[5] & 0x0f) === 0x0f) {
    vPad._isDragonRiseFormat = true;
  }

  const candidatePairs = [
    [0, 1],
    [3, 4],
    [2, 3],
    [1, 2],
  ];
  const isCenterByte = (v) => v >= 0x70 && v <= 0x8f;
  const isFirstPacket = !vPad._restBytes;

  if (isFirstPacket) {
    vPad._restBytes = new Uint8Array(bytes);
    vPad._axisBytes = new Set();
    vPad._sawCenterBytes = new Set();
    vPad._constCenterBytes = new Set();
    for (let i = 0; i < bytes.length; i++) {
      if (isCenterByte(bytes[i])) {
        vPad._constCenterBytes.add(i);
        if (i <= 4) vPad._sawCenterBytes.add(i);
      }
    }
  } else {
    for (let i = 0; i < bytes.length; i++) {
      if (isCenterByte(bytes[i])) {
        if (i <= 4) vPad._sawCenterBytes.add(i);
      } else {
        vPad._constCenterBytes.delete(i);
      }
    }
  }

  if (vPad._isDragonRiseFormat) {
    for (let i = 5; i < bytes.length; i++) {
      vPad._axisBytes.delete(i);
    }
    for (let i = 0; i <= 4 && i < bytes.length; i++) {
      if (isCenterByte(bytes[i])) {
        vPad._axisBytes.add(i);
      }
    }
  }

  const hasAnyConfirmedPair = () => {
    for (const [px, py] of candidatePairs) {
      if (py < bytes.length && vPad._axisBytes.has(px) && vPad._axisBytes.has(py)) return true;
    }
    return false;
  };

  // Confirm any candidate X/Y pair once both bytes have been observed in the neutral center range
  // (including disjoint trailing pairs that consume the entire report such as [128,128,128,128] and
  // overlapping pairs such as [1,2] behind centered byte 0), while only blocking post-packet-0
  // overlapping expansion when it would consume the final remaining button byte (e.g. [128,128,0] -> 0x80).
  for (const [ix, iy] of candidatePairs) {
    if (iy >= bytes.length) continue;
    if (vPad._isDragonRiseFormat && iy >= 5) continue;
    if (vPad._axisBytes.has(ix) && vPad._axisBytes.has(iy)) continue;
    const isOverlapping = vPad._axisBytes.has(ix) || vPad._axisBytes.has(iy);
    const newBytesNeeded = (vPad._axisBytes.has(ix) ? 0 : 1) + (vPad._axisBytes.has(iy) ? 0 : 1);
    if (
      !isFirstPacket &&
      isOverlapping &&
      hasAnyConfirmedPair() &&
      vPad._axisBytes.size + newBytesNeeded >= bytes.length
    ) {
      continue;
    }

    if (vPad._sawCenterBytes.has(ix) && vPad._sawCenterBytes.has(iy)) {
      vPad._axisBytes.add(ix);
      vPad._axisBytes.add(iy);
    }
  }

  const rest = vPad._restBytes;
  const isDragonRise = bytes.length >= 7 && (vPad._isDragonRiseFormat || (rest[5] & 0x0f) === 0x0f);

  // Detect X/Y D-Pad byte pair across standard & alternate HID axis offsets (`[0,1]`, `[3,4]`, `[2,3]`, `[1,2]`)
  const isPrimaryWakeByte = (idx) =>
    vPad._sawCenterBytes.has(idx) ||
    isCenterByte(bytes[idx]) ||
    bytes[idx] === 0x00 ||
    bytes[idx] === 0xff;
  let usedPrimaryWake = false;
  let axX = 0;
  let axY = 0;
  let confirmedUsedConstPad = false;
  for (const [ix, iy] of candidatePairs) {
    if (iy < bytes.length && vPad._axisBytes.has(ix) && vPad._axisBytes.has(iy)) {
      const vx = (bytes[ix] - 127.5) / 127.5;
      const vy = (bytes[iy] - 127.5) / 127.5;
      if (Math.abs(vx) > 0.35 || Math.abs(vy) > 0.35 || (axX === 0 && axY === 0)) {
        axX = Math.abs(vx) > 0.35 ? Math.sign(vx) : 0;
        axY = Math.abs(vy) > 0.35 ? Math.sign(vy) : 0;
        if (axX !== 0 || axY !== 0) {
          confirmedUsedConstPad = ix === 1 && iy === 2 && vPad._constCenterBytes.has(2);
          break;
        }
      }
    }
  }
  if (
    ((axX === 0 && axY === 0) || confirmedUsedConstPad) &&
    bytes.length >= 2 &&
    !(vPad._axisBytes.has(0) && vPad._axisBytes.has(1)) &&
    isPrimaryWakeByte(0) &&
    isPrimaryWakeByte(1)
  ) {
    const vx = (bytes[0] - 127.5) / 127.5;
    const vy = (bytes[1] - 127.5) / 127.5;
    const wx = Math.abs(vx) > 0.35 ? Math.sign(vx) : 0;
    const wy = Math.abs(vy) > 0.35 ? Math.sign(vy) : 0;
    if (wx !== 0 || wy !== 0) {
      axX = wx;
      axY = wy;
      usedPrimaryWake = true;
    }
  }

  // Clear button states
  for (let i = 0; i < vPad.buttons.length; i++) {
    vPad.buttons[i].pressed = false;
    vPad.buttons[i].value = 0;
  }

  // Standard DragonRise / Microntek USB SNES (`byte[5]` upper nibble = buttons 0..3, lower nibble = hat; `byte[6]` = L, R, Select, Start)
  if (isDragonRise) {
    const b5 = bytes[5];
    const b6 = bytes[6];
    for (let k = 0; k < 4; k++) {
      const on = ((b5 >>> (4 + k)) & 1) === 1;
      vPad.buttons[k].pressed = on;
      vPad.buttons[k].value = on ? 1 : 0;
    }
    const hat = b5 & 0x0f;
    if (hat < 8 && axX === 0 && axY === 0) {
      const dirs = [
        [0, -1],
        [1, -1],
        [1, 0],
        [1, 1],
        [0, 1],
        [-1, 1],
        [-1, 0],
        [-1, -1],
      ];
      axX = dirs[hat][0];
      axY = dirs[hat][1];
    }
    const setBtn = (idx, on) => {
      if (idx < vPad.buttons.length) {
        vPad.buttons[idx].pressed = on;
        vPad.buttons[idx].value = on ? 1 : 0;
      }
    };
    // Shoulder L / R -> slots 4, 5
    setBtn(4, (b6 & 0x01) !== 0);
    setBtn(5, (b6 & 0x02) !== 0);
    if ((b6 & 0x30) !== 0 || vPad._uses10BtnMeta) {
      // 10-button DragonRise layout: bits 2,3 = L2,R2 (slots 6,7), bits 4,5 = Select,Start (slots 8,9)
      if ((b6 & 0x30) !== 0) vPad._uses10BtnMeta = true;
      setBtn(6, (b6 & 0x04) !== 0);
      setBtn(7, (b6 & 0x08) !== 0);
      setBtn(8, (b6 & 0x10) !== 0);
      setBtn(9, (b6 & 0x20) !== 0);
    } else {
      // 8-button USB SNES layout: bits 2,3 = Select,Start -> aligned directly to slots 8,9 consumed by sampleRawGamepad!
      setBtn(8, (b6 & 0x04) !== 0);
      setBtn(9, (b6 & 0x08) !== 0);
    }
  } else {
    // Generic fallback: decode all non-axis, non-constant-centered-padding bytes from byte 0 onward
    const activeBits = [];
    for (let bi = 0; bi < bytes.length; bi++) {
      if (vPad._axisBytes.has(bi) || vPad._constCenterBytes.has(bi)) continue;
      if (usedPrimaryWake && (bi === 0 || bi === 1)) continue;
      if (bi < rest.length) {
        // Clear any bit that was held on packet 0 as soon as 0 is observed in that bit
        rest[bi] &= bytes[bi];
      }
      const baseByte = bi < rest.length ? rest[bi] : 0;
      const diff = bytes[bi] & ~baseByte;
      for (let bit = 0; bit < 8; bit++) {
        if (((baseByte >>> bit) & 1) === 0) {
          activeBits.push(((diff >>> bit) & 1) === 1);
        }
      }
    }
    if (activeBits.length <= 8) {
      // Single button byte (8-button USB SNES layout): 0..5 = Face + L/R, 6..7 = Select/Start -> slots 8,9
      for (let i = 0; i < Math.min(6, activeBits.length); i++) {
        vPad.buttons[i].pressed = activeBits[i];
        vPad.buttons[i].value = activeBits[i] ? 1 : 0;
      }
      if (activeBits.length > 6) {
        vPad.buttons[8].pressed = activeBits[6];
        vPad.buttons[8].value = activeBits[6] ? 1 : 0;
      }
      if (activeBits.length > 7) {
        vPad.buttons[9].pressed = activeBits[7];
        vPad.buttons[9].value = activeBits[7] ? 1 : 0;
      }
    } else {
      for (let i = 0; i < Math.min(vPad.buttons.length, activeBits.length); i++) {
        vPad.buttons[i].pressed = activeBits[i];
        vPad.buttons[i].value = activeBits[i] ? 1 : 0;
      }
    }
  }

  vPad.axes[0] = axX;
  vPad.axes[1] = axY;
}

async function pairWebHidUsbReceiver() {
  if (!navigator.hid || typeof navigator.hid.requestDevice !== "function") return;
  try {
    const devices = await navigator.hid.requestDevice({
      filters: [
        { usagePage: 0x01, usage: 0x04 }, // Joystick
        { usagePage: 0x01, usage: 0x05 }, // Gamepad
      ],
    });
    for (const dev of devices) {
      const existing = webHidPads.find((p) => p._dev === dev);
      if (existing) {
        if (!dev.opened) await dev.open();
        existing.connected = true;
        existing._restBytes = null;
        existing._axisBytes = null;
        existing._sawCenterBytes = null;
        existing._constCenterBytes = null;
        continue;
      }
      if (!dev.opened) await dev.open();
      const vidPid = `${hex4(dev.vendorId)}:${hex4(dev.productId)}`;
      const vPad = {
        id: `${dev.productName || "USB SNES Receiver"} (${vidPid})`,
        index: 100 + webHidPads.length,
        connected: true,
        mapping: "",
        axes: [0, 0, 0, 0],
        buttons: Array.from({ length: 10 }, () => ({ pressed: false, value: 0 })),
        _dev: dev,
        _isWebHid: true,
        _vidPid: vidPid,
        _prodName: String(dev.productName || "").trim().toLowerCase(),
        _restBytes: null,
        _axisBytes: null,
        _sawCenterBytes: null,
        _constCenterBytes: null,
        _isDragonRiseFormat: false,
        _uses10BtnMeta: false,
      };
      dev.addEventListener("inputreport", (ev) => {
        const view = new Uint8Array(ev.data.buffer, ev.data.byteOffset, ev.data.byteLength);
        const oldX = vPad.axes[0], oldY = vPad.axes[1];
        decodeWebHidReport(vPad, view);
        vPad.timestamp = ev.timeStamp;
        // Keep short USB taps even if both reports arrive between draws.
        // Ignore unchanged reports and receivers already handled by Chrome.
        let bits = 0;
        for (let i = 0; i < vPad.buttons.length; i++) {
          if (vPad.buttons[i].pressed) bits |= 1 << i;
        }
        // Aim can change and return to neutral between draws while a
        // button stays down. Keep those reports in the same ordered queue.
        const aimOnly = bits === vPad.lastButtons;
        if (aimOnly && (!bits || (oldX === vPad.axes[0] && oldY === vPad.axes[1]))) return;
        vPad.lastButtons = bits;
        if (currentScreen !== "match" || paused || replayActive) return;
        const slot = connectedSlots.findIndex(p => p.index === vPad.index && p.id === vPad.id);
        if (slot < 0) return;
        const state = padEdges[slot] ??= { pending: new Set() };
        const reports = state.reports ??= [];
        if (reports.length >= 64) {
          // Under pressure discard an old stick update before a button edge.
          const oldestAim = reports.findIndex(report => report.aimOnly);
          if (oldestAim < 0 && aimOnly) return;
          reports.splice(Math.max(0, oldestAim), 1);
        }
        reports.push({ at: ev.timeStamp, aimOnly, sample: readPhysicalGamepad(vPad) });
      });
      webHidPads.push(vPad);
    }
    updateGamepadBadges();
    GameAudio.uiConfirm();
  } catch (_err) {
    // User cancelled WebHID chooser or device busy
  }
}

if (navigator.hid && typeof navigator.hid.addEventListener === "function") {
  navigator.hid.addEventListener("disconnect", (ev) => {
    for (const p of webHidPads) {
      if (p._dev === ev.device) {
        p.connected = false;
        p.axes[0] = 0;
        p.axes[1] = 0;
        for (let bi = 0; bi < p.buttons.length; bi++) {
          p.buttons[bi].pressed = false;
          p.buttons[bi].value = 0;
        }
      }
    }
    updateGamepadBadges();
  });
}

function updateGamepadBadges() {
  const pads = getConnectedPads();
  const pill = document.getElementById("gamepad-status-pill");
  const titlePad = document.getElementById("title-pad-pill");
  if (pads.length > 0) {
    const label = classifyGamepadVendor(pads[0].id, pads[0].buttons ? pads[0].buttons.length : 16);
    const extra = pads.length > 1 ? ` · 2P READY (${pads.length})` : "";
    pill.textContent = `${label}${extra}`;
    pill.classList.add("pad-connected");
    if (titlePad) {
      titlePad.textContent =
        pads.length >= 2
          ? `${pads.length} CONTROLLERS CONNECTED · PRESS START OR B`
          : `${label} CONNECTED · PRESS START OR B`;
    }
  } else {
    pill.textContent = "PAD / KEYBOARD READY";
    pill.classList.remove("pad-connected");
    if (titlePad) titlePad.textContent = "PLUG IN ANY SNES / XBOX / PS5 / USB PAD & PRESS START";
  }

  // Update Dual-Pad Live Slot Pills on SCREEN 5
  for (let slot = 0; slot < 2; slot++) {
    const box = document.getElementById(`pad-slot-${slot}`);
    const txt = document.getElementById(`pad-slot-${slot}-text`);
    if (!box || !txt) continue;
    const p = pads[slot];
    if (p) {
      const shortVendor = classifyGamepadVendor(p.id, p.buttons ? p.buttons.length : 16);
      box.classList.add("connected");
      txt.textContent = `${shortVendor} · ${p.buttons.length}B/${p.axes.length}A (${String(p.id).slice(0, 28)})`;
    } else {
      box.classList.remove("connected");
      txt.textContent = `Waiting — Press START or B on Controller ${slot + 1}`;
    }
  }

  const guide = document.getElementById("pad-connect-guide");
  if (guide) {
    guide.hidden = pads.length >= 2;
  }

  // Automatically enable LOCAL 2P (Home vs Away) the first time 2 controllers connect outside a live match!
  if (
    !autoSwitchedTo2P &&
    pads.length >= 2 &&
    currentScreen !== "match" &&
    (!pendingOfficialFixture || pendingOfficialFixture.result_source === "played_vs_friend")
  ) {
    autoSwitchedTo2P = true;
    const local2pIdx = SIDE_MODES.findIndex((m) => m.id === "local_2p");
    if (local2pIdx >= 0 && pmSideIdx === 0) {
      pmSideIdx = local2pIdx;
      if (currentScreen === "prematch") renderPreMatchScreen();
    }
  }
  renderControlBindingLists();
}

function syncGamepadConnectionState() {
  const pads = getConnectedPads();
  let changed = pads.length !== connectedSlots.length;
  for (let i = 0; i < pads.length; i++) {
    const p = pads[i], last = connectedSlots[i];
    if (!last || p.index !== last.index || p.id !== last.id) {
      connectedSlots[i] = { index: p.index, id: p.id };
      changed = true;
    }
  }
  if (changed) {
    connectedSlots.length = pads.length;
    padEdges.length = 0;
    updateGamepadBadges();
  }
}

window.addEventListener("gamepadconnected", updateGamepadBadges);
window.addEventListener("gamepaddisconnected", updateGamepadBadges);

function decodeHatDirection(hatVal) {
  // Standard 8-way HID POV hat encodes active steps 0..7 in [-1.0, +1.0] (-1, -5/7, -3/7, -1/7, +1/7, +3/7, +5/7, +1);
  // neutral/released is > 1.05 (e.g. +1.2857 / +3.2857), and an unused 0-centered axis sits near 0.0 (|v| <= 0.06).
  if (hatVal < -1.05 || hatVal > 1.05 || Math.abs(hatVal) <= 0.06) return [0, 0];
  const step = Math.max(0, Math.min(7, Math.round(((hatVal + 1.0) * 7.0) / 2.0)));
  const dirs = [
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
  ];
  return dirs[step] || [0, 0];
}

function updatePadAxisTrackers(pad) {
  if (!pad.axes || pad.axes.length === 0) return null;
  const key = `${pad.index}|${pad.id}`;
  let states = padAxisBaselines.get(key);
  if (!states || states.length !== pad.axes.length) {
    states = Array.from(pad.axes, (v) => {
      const num = Number(v || 0);
      return {
        initial: num,
        min: num,
        max: num,
        sawCenter: Math.abs(num) < 0.35,
      };
    });
    padAxisBaselines.set(key, states);
    return states;
  }
  for (let i = 0; i < pad.axes.length; i++) {
    const raw = Number(pad.axes[i] || 0);
    const st = states[i];
    if (raw < st.min) st.min = raw;
    if (raw > st.max) st.max = raw;
    if (Math.abs(raw) < 0.35 || (st.min < -0.4 && st.max > 0.4)) {
      st.sawCenter = true;
    }
  }
  return states;
}

function evalCustomBinding(pad, spec, axisStates) {
  if (!spec) return false;
  if (spec.type === "btn") {
    const bt = pad.buttons[spec.index];
    return Boolean(bt && (bt.pressed || bt.value > 0.4));
  }
  if (spec.type === "axis") {
    const v = Number(pad.axes[spec.index] || 0);
    return v * spec.sign > 0.45;
  }
  if (spec.type === "hat") {
    const v = Number(pad.axes[spec.index] || 0);
    const [hx, hy] = decodeHatDirection(v);
    if (spec.dx && spec.dy) return hx === spec.dx && hy === spec.dy;
    if (spec.dx) return hx === spec.dx;
    if (spec.dy) return hy === spec.dy;
    // Backwards-compatibility if a legacy single-value hat binding was stored in localStorage
    if (typeof spec.value === "number") {
      const [shx, shy] = decodeHatDirection(spec.value);
      return (shx !== 0 && hx === shx) || (shy !== 0 && hy === shy);
    }
    return false;
  }
  return false;
}

function stepPadCalibrationWizard() {
  if (!calibState) return;
  const pads = getConnectedPads();
  if (!pads.length) return;

  const step = CALIB_STEPS[calibState.stepIdx];
  if (!step) return;

  let anyHeldDuringRelease = false;
  let detectedSpec = null;

  for (const pad of pads) {
    const axisStates = updatePadAxisTrackers(pad);

    let btnPressedIdx = -1;
    for (let bi = 0; bi < pad.buttons.length; bi++) {
      const bt = pad.buttons[bi];
      if (bt && (bt.pressed || bt.value > 0.5)) {
        btnPressedIdx = bi;
        break;
      }
    }

    let hatDir = [0, 0];
    if (pad.axes && pad.axes.length > 9) {
      hatDir = decodeHatDirection(Number(pad.axes[9] || 0));
    }

    if (calibState.waitingRelease) {
      const primaryActive =
        pad.axes &&
        ((pad.axes.length > 0 && Math.abs(Number(pad.axes[0] || 0)) > 0.4) ||
          (pad.axes.length > 1 && Math.abs(Number(pad.axes[1] || 0)) > 0.4));
      let secActive = false;
      if (pad.axes && axisStates) {
        for (let ai = 2; ai < pad.axes.length; ai++) {
          if (ai === 9) continue;
          const v = Number(pad.axes[ai] || 0);
          const st = axisStates[ai];
          if ((ai >= 6 || (st && st.sawCenter)) && Math.abs(v) > 0.45) {
            secActive = true;
            break;
          }
        }
      }
      if (btnPressedIdx >= 0 || hatDir[0] !== 0 || hatDir[1] !== 0 || primaryActive || secActive) {
        anyHeldDuringRelease = true;
      }
      continue;
    }

    let activeSpec = null;
    if (btnPressedIdx >= 0) {
      activeSpec = { type: "btn", index: btnPressedIdx };
    } else if (hatDir[0] !== 0 || hatDir[1] !== 0) {
      const wantVert = step.key === "up" || step.key === "down";
      const wantHoriz = step.key === "left" || step.key === "right";
      if (wantVert && hatDir[1] !== 0) {
        activeSpec = { type: "hat", index: 9, dx: 0, dy: hatDir[1] };
      } else if (wantHoriz && hatDir[0] !== 0) {
        activeSpec = { type: "hat", index: 9, dx: hatDir[0], dy: 0 };
      } else {
        activeSpec = {
          type: "hat",
          index: 9,
          dx: hatDir[0] !== 0 && hatDir[1] === 0 ? hatDir[0] : 0,
          dy: hatDir[1] !== 0 && hatDir[0] === 0 ? hatDir[1] : hatDir[1] || 0,
        };
      }
    } else if (pad.axes) {
      const rest = calibState.restAxes.get(pad.index) || [];
      for (let ai = 0; ai < pad.axes.length; ai++) {
        if (ai === 9) continue;
        const v = Number(pad.axes[ai] || 0);
        const r = rest[ai] || 0;
        const st = axisStates && ai < axisStates.length ? axisStates[ai] : null;
        const effectiveRest = ai >= 2 && ai <= 5 && st && !st.sawCenter && Math.abs(r) > 0.80 ? r : 0;
        if (Math.abs(v - effectiveRest) > 0.55 && Math.abs(v) > 0.45) {
          activeSpec = { type: "axis", index: ai, sign: v > effectiveRest ? 1 : -1 };
          break;
        }
      }
    }

    if (activeSpec && !detectedSpec) {
      detectedSpec = activeSpec;
    }
  }

  if (calibState.waitingRelease) {
    if (!anyHeldDuringRelease) {
      calibState.waitingRelease = false;
      for (const pad of pads) {
        calibState.restAxes.set(
          pad.index,
          Array.from(pad.axes || [], (v) => Number(v || 0))
        );
      }
    }
    return;
  }

  if (detectedSpec) {
    calibState.draft[step.key] = detectedSpec;
    calibState.stepIdx++;
    calibState.waitingRelease = true;
    GameAudio.uiTick(540);
    advanceOrFinishCalibration();
  }
}

function advanceOrFinishCalibration() {
  const banner = document.getElementById("pad-calib-banner");
  const promptEl = document.getElementById("pad-calib-prompt");
  if (!calibState || calibState.stepIdx >= CALIB_STEPS.length) {
    if (calibState) {
      customPadMap = calibState.draft;
      try {
        localStorage.setItem(PAD_CUSTOM_MAP_KEY, JSON.stringify(customPadMap));
        localStorage.setItem(PAD_PROFILE_STORAGE_KEY, "custom");
      } catch (_e) {}
      const sel = document.getElementById("pad-profile-select");
      if (sel) sel.value = "custom";
      GameAudio.uiConfirm();
    }
    calibState = null;
    if (banner) banner.hidden = true;
    return;
  }
  if (banner) banner.hidden = false;
  if (promptEl) {
    promptEl.textContent = `STEP ${calibState.stepIdx + 1}/${CALIB_STEPS.length}: ${CALIB_STEPS[calibState.stepIdx].label}`;
  }
}

function startPadCalibration() {
  calibState = {
    stepIdx: 0,
    draft: {},
    waitingRelease: true,
    restAxes: new Map(),
  };
  advanceOrFinishCalibration();
}

function applyCircularDeadzone(rawX, rawY, deadzone = 0.12) {
  const mag = Math.hypot(rawX, rawY);
  if (mag <= deadzone) return [0, 0];
  const clamped = Math.min(1.0, mag);
  const scaled = (clamped - deadzone) / (1.0 - deadzone);
  return [(rawX / mag) * scaled, (rawY / mag) * scaled];
}

/**
 * PSFC RP2040 pad (firmware/): pid.codes VID 0x1209 / PID 0xF5FC. Since firmware v2 it reports
 * PHYSICAL buttons in W3C standard-gamepad order (bit0 south .. bit15 dpad right), so Layer 1
 * reads it with the standard layout even though the browser exposes `mapping === ""`.
 */
function isPsfcPadId(idStr) {
  const s = String(idStr || "").toLowerCase();
  return (s.includes("1209") && s.includes("f5fc")) || s.includes("parallel season");
}

/** Glyph family for one pad: "xbox" | "ps" | "switch" | "snes" | "modern". */
function detectPromptStyleForPad(p) {
  if (!p) return "modern";
  const idLc = String(p.id || "").toLowerCase();
  const btnCount = p.buttons ? p.buttons.length : 16;
  const profSel = document.getElementById("pad-profile-select");
  const hwProf = profSel ? profSel.value : "auto";
  if (isPsfcPadId(idLc)) return "modern";
  if (hwProf === "snes_usb" || hwProf === "snes_std" || (hwProf === "auto" && isSnesSignature(idLc, btnCount))) {
    return "snes";
  }
  if (hwProf === "switch" || idLc.includes("057e") || idLc.includes("pro controller") || idLc.includes("joy-con") || idLc.includes("nintendo")) {
    return "switch";
  }
  if (idLc.includes("054c") || idLc.includes("dualsense") || idLc.includes("dualshock") || idLc.includes("wireless controller")) {
    return "ps";
  }
  if (idLc.includes("045e") || idLc.includes("xbox") || idLc.includes("xinput")) {
    return "xbox";
  }
  return "modern";
}

function detectConnectedPromptStyle() {
  const pads = getConnectedPads();
  if (!pads.length) return "modern";
  return detectPromptStyleForPad(pads[0]);
}

/**
 * Prompt family for a human slot (0 = P1, 1 = P2): the pad they are using, or the
 * keyboard layout that slot reads (P1 WASD/Space…, P2 arrows/numpad).
 */
function promptFamilyForSlot(slot) {
  const pads = getConnectedPads();
  if (slot === 0) {
    if (lastPrimaryInputKind === "pad" && pads[lastPrimaryPadIndex]) {
      return detectPromptStyleForPad(pads[lastPrimaryPadIndex]);
    }
    return pads.length && lastPrimaryInputKind === "pad" ? detectPromptStyleForPad(pads[0]) : "keyboard";
  }
  return pads[1] ? detectPromptStyleForPad(pads[1]) : "keyboard_p2";
}

/**
 * Layer 1 (Hardware -> Canonical Physical Gamepad):
 * Normalizes Xbox, PlayStation, Switch Pro, DirectInput, 2.4GHz/USB/BT SNES, WebHID, and
 * Calibrated Custom pads into a single device-independent physical snapshot with true 360°
 * radial deadzones and 0.0–1.0 analog trigger pressure.
 */
function samplePhysicalGamepad(logicalSlot) {
  if (!framePhysical) return readPhysicalGamepad(getConnectedPads()[logicalSlot]);
  return framePhysical[logicalSlot] ??= readPhysicalGamepad(getConnectedPads()[logicalSlot]);
}

// High-refresh displays can poll a whole button tap between two sim ticks.
// Remember rising edges only: releasing a charged shot must never cost a
// further tick. Keep brief flicks too, but use live movement and trigger pressure.
function latchPadPresses(deadline) {
  for (let i = 0; i < framePads.length; i++) {
    const phys = samplePhysicalGamepad(i);
    const state = padEdges[i] ??= { pending: new Set() };
    const reports = state.reports;
    while (reports?.length && reports[0].at <= deadline) {
      latchPadSample(state, reports.shift().sample);
    }
    // A newly reported controller state cannot apply to an earlier tick.
    // Without a hardware timestamp, we only know the input is current
    // on this refresh. Applying it to earlier ticks overcharges new shots.
    const stamp = phys?.rawPad.timestamp;
    if (!phys || (deadline !== Infinity && (!(stamp > 0) || stamp > deadline))) continue;
    latchPadSample(state, phys);
  }
}

function latchPadSample(state, phys) {
  if (state.sample === phys) return;
  const previous = state.sample?.buttons;
  const attack = controlProfile.attack;
  const kick = state.kick;
  // Preserve the last directed sample while charging, even if the stick
  // and the button both return to neutral before the next simulation tick.
  if ((phys.lx || phys.ly) && previous && (previous[attack.shoot] || previous[attack.cross] ||
      previous[attack.pass] || previous[attack.throughBall])) {
    state.heldAim = phys;
  }
  const active = Math.hypot(Math.round(phys.rx * 127), Math.round(phys.ry * 127)) > 0.58 * 127;
  if (active && !state.active) state.flick = { rx: phys.rx, ry: phys.ry };
  state.active = active;
  for (const key of Object.keys(phys.buttons)) {
    if (key !== "start" && phys.buttons[key] && !previous?.[key]) {
      // Preserve only overlapping edges. A released LB followed by Shoot
      // must not become a chip, and held buttons must release immediately.
      for (const old of state.pending) {
        // Starting a sprint is movement, not a replacement for a tap.
        // Keep the kick in this tick and sample trigger depth live.
        if (key === attack.sprint && old === kick?.key) continue;
        if (!phys.buttons[old]) state.pending.delete(old);
      }
      // A release and a re-press can both be sampled between ticks at
      // 120 Hz. Send the release first so a low shot cannot become a hold.
      if (key === controlProfile.attack.shoot && state.shotDown) state.repress = key;
      state.pending.add(key);
      if (key === attack.pass && kick && (kick.key === attack.shoot || kick.key === attack.cross)
          && key !== kick.key && kick.key !== state.repress) {
        // Retain the order only for distinct samples. Simultaneous button
        // combinations and defensive inputs still use the normal mapping.
        state.fakeStart = kick;
      }
      if (key === attack.pass || key === attack.shoot || key === attack.cross || key === attack.throughBall) {
        state.kick = { key, sample: phys };
      }
    }
  }
  state.sample = phys;
}

function readPhysicalGamepad(pad) {
  if (!pad) return null;

  const profileSel = document.getElementById("pad-profile-select");
  const profile = profileSel ? profileSel.value : "auto";
  const idLc = String(pad.id || "").toLowerCase();
  const btnCount = pad.buttons ? pad.buttons.length : 0;
  const axisStates = updatePadAxisTrackers(pad);

  // PSFC RP2040 pad reports physical buttons in standard order (see firmware/README.md)
  const isPsfcPad = isPsfcPadId(idLc) && profile === "auto";
  const snesDetected = !isPsfcPad && isSnesSignature(idLc, btnCount);
  const useCustom = profile === "custom" && customPadMap;
  const isSnesUsb =
    profile === "snes_usb" ||
    (profile === "auto" && snesDetected && pad.mapping !== "standard");
  const isSnesStd =
    profile === "snes_std" ||
    (profile === "auto" && snesDetected && pad.mapping === "standard");
  const isSnesMode = isSnesUsb || isSnesStd || (useCustom && snesDetected);
  const isSwitchSwap = profile === "switch";
  const isDirectInput =
    profile === "dinput" ||
    (profile === "auto" &&
      !isSnesUsb &&
      !isPsfcPad &&
      pad.mapping !== "standard" &&
      !idLc.includes("xbox") &&
      !idLc.includes("xinput") &&
      !idLc.includes("045e") &&
      !idLc.includes("054c") &&
      !idLc.includes("dualsense") &&
      !idLc.includes("dualshock"));

  const readAxisRaw = (idx) => {
    if (!pad.axes || idx >= pad.axes.length) return 0;
    const raw = Number(pad.axes[idx] || 0);
    const st = axisStates && idx < axisStates.length ? axisStates[idx] : null;
    // Reject unpressed DirectInput Z/Rz trigger axes (2..5) stuck at ±1.0 until center (`|raw| < 0.35`) or full-swing is observed!
    if (idx >= 2 && idx <= 5 && st && !st.sawCenter && Math.abs(st.initial) > 0.80 && Math.abs(raw - st.initial) < 0.25) {
      return 0;
    }
    return Math.max(-1, Math.min(1, raw));
  };

  const b = (i) => Boolean(pad.buttons[i] && (pad.buttons[i].pressed || pad.buttons[i].value > 0.42));
  const trigVal = (i) => {
    const bt = pad.buttons[i];
    if (!bt) return 0;
    const v = typeof bt.value === "number" ? Math.max(0, Math.min(1, bt.value)) : 0;
    if (v > 0.02) return v;
    return bt.pressed ? 1.0 : 0;
  };

  let lx = 0;
  let ly = 0;
  let rx = 0;
  let ry = 0;
  let south = false;
  let east = false;
  let west = false;
  let north = false;
  let lb = false;
  let rb = false;
  let ltValue = 0;
  let rtValue = 0;
  let selectBtn = false;
  let startBtn = false;
  let l3 = false;
  let r3 = false;

  if (useCustom) {
    if (evalCustomBinding(pad, customPadMap.left, axisStates)) lx -= 1;
    if (evalCustomBinding(pad, customPadMap.right, axisStates)) lx += 1;
    if (evalCustomBinding(pad, customPadMap.up, axisStates)) ly -= 1;
    if (evalCustomBinding(pad, customPadMap.down, axisStates)) ly += 1;
    if (lx === 0 && ly === 0) {
      [lx, ly] = shapeStick(readAxisRaw(0), readAxisRaw(1));
    }
    south = evalCustomBinding(pad, customPadMap.south, axisStates);
    east = evalCustomBinding(pad, customPadMap.east, axisStates);
    west = evalCustomBinding(pad, customPadMap.west, axisStates);
    north = evalCustomBinding(pad, customPadMap.north, axisStates);
    lb = evalCustomBinding(pad, customPadMap.l1, axisStates);
    rb = evalCustomBinding(pad, customPadMap.r1, axisStates);
    selectBtn = evalCustomBinding(pad, customPadMap.select, axisStates);
    startBtn = evalCustomBinding(pad, customPadMap.start, axisStates);
  } else {
    // True 360-degree radial circular deadzone (no 8-way axis snapping!)
    [lx, ly] = isSnesMode
      ? applyCircularDeadzone(readAxisRaw(0), readAxisRaw(1), 0.25)
      : shapeStick(readAxisRaw(0), readAxisRaw(1));
    if (!isSnesMode) {
      const rawRx = readAxisRaw(2);
      const rawRy =
        (isDirectInput || isPsfcPad) && pad.axes && pad.axes.length >= 6 && Math.abs(readAxisRaw(3)) < 0.05
          ? readAxisRaw(5)
          : readAxisRaw(3);
      [rx, ry] = shapeStick(rawRx, rawRy, true);
    }

    let dpadX = 0;
    let dpadY = 0;
    if (b(14)) dpadX -= 1;
    if (b(15)) dpadX += 1;
    if (b(12)) dpadY -= 1;
    if (b(13)) dpadY += 1;

    // Fallback secondary D-Pad axes (`axes[4]/axes[5]` or `axes[6]/axes[7]` on multi-axis USB adapters)
    if (dpadX === 0 && dpadY === 0 && lx === 0 && ly === 0 && pad.axes && !isPsfcPad) {
      for (const [axI, ayI] of [
        [6, 7],
        [4, 5],
        [2, 3],
      ]) {
        if (isSnesMode || axI >= 4) {
          const sx = readAxisRaw(axI);
          const sy = readAxisRaw(ayI);
          if (Math.abs(sx) > 0.45 || Math.abs(sy) > 0.45) {
            dpadX = Math.abs(sx) > 0.45 ? Math.sign(sx) : 0;
            dpadY = Math.abs(sy) > 0.45 ? Math.sign(sy) : 0;
            break;
          }
        }
      }
    }

    // Stateless 8-way POV Hat switch (`axes[9]`): active in [-1.0, +1.0], neutral > +1.05 or 0.0
    if (dpadX === 0 && dpadY === 0 && lx === 0 && ly === 0 && pad.axes && pad.axes.length > 9 && !isPsfcPad) {
      const [hx, hy] = decodeHatDirection(Number(pad.axes[9] || 0));
      dpadX = hx;
      dpadY = hy;
    }

    if (lx === 0 && ly === 0 && (dpadX !== 0 || dpadY !== 0)) {
      lx = dpadX;
      ly = dpadY;
    }

    if (isSnesUsb) {
      // Classic 2.4GHz / USB SNES HID (`0079:0011` / `0810:e501`): 0=X(Top), 1=A(Right), 2=B(Bottom), 3=Y(Left)
      north = b(0);
      east = b(1);
      south = b(2);
      west = b(3);
      lb = b(4);
      rb = b(5);
      ltValue = btnCount >= 10 && b(6) ? 1.0 : 0.0;
      rtValue = btnCount >= 10 && b(7) ? 1.0 : 0.0;
      selectBtn = b(8) || (btnCount <= 9 && b(6));
      startBtn = b(9) || (btnCount <= 9 && b(7));
    } else if (isSnesStd) {
      south = b(0);
      east = b(1);
      west = b(2);
      north = b(3);
      lb = b(4);
      rb = b(5);
      selectBtn = b(8) || (btnCount <= 9 && b(6));
      startBtn = b(9) || (btnCount <= 9 && b(7));
    } else if (isSwitchSwap) {
      south = b(1);
      east = b(0);
      west = b(3);
      north = b(2);
      lb = b(4);
      rb = b(5);
      ltValue = trigVal(6);
      rtValue = trigVal(7);
      selectBtn = b(8);
      startBtn = b(9);
      l3 = b(10);
      r3 = b(11);
    } else if (isDirectInput) {
      south = b(1);
      east = b(2);
      west = b(0);
      north = b(3);
      lb = b(4);
      rb = b(5);
      ltValue = btnCount > 9 ? trigVal(6) : 0;
      rtValue = btnCount > 9 ? trigVal(7) : 0;
      selectBtn = b(8) || (btnCount <= 9 && b(6));
      startBtn = b(9) || (btnCount <= 9 && b(7));
      l3 = b(10);
      r3 = b(11);
    } else {
      // Standard W3C Xbox / PlayStation / 8BitDo XInput layout
      south = b(0);
      east = b(1);
      west = b(2);
      north = b(3);
      lb = b(4);
      rb = b(5);
      ltValue = trigVal(6);
      rtValue = trigVal(7);
      selectBtn = b(8);
      startBtn = b(9);
      l3 = b(10);
      r3 = b(11);
    }
  }

  // Normalize diagonal D-Pad vectors so 8-way SNES/D-Pad movement stays unit length
  const magL = Math.hypot(lx, ly);
  if (magL > 1.0) {
    lx /= magL;
    ly /= magL;
  }

  // Retro 6-button SNES pad synthesis: single L/R shoulders act as LB+LT and RT cleanly through Layer 2!
  const snesTwoShoulder = isSnesMode || useCustom;
  let lt = ltValue > 0.10;
  let rt = rtValue > 0.10;
  if (snesTwoShoulder) {
    if (rb || rt) {
      rt = true;
      rtValue = 1.0;
    }
    if (lb || lt) {
      lb = true;
      lt = true;
      ltValue = 1.0;
    }
  }

  return {
    lx,
    ly,
    rx,
    ry,
    ltValue,
    rtValue,
    isSnesMode: snesTwoShoulder,
    buttons: {
      south,
      east,
      west,
      north,
      lb,
      rb: snesTwoShoulder ? false : rb,
      lt,
      rt,
      select: selectBtn,
      start: startBtn,
      l3,
      r3,
    },
    id: pad.id,
    rawPad: pad,
  };
}

/**
 * Layer 2 (ControlProfile Attack & Defense Binding Maps -> Deterministic Sim InputFrame):
 * Evaluates both context-separated maps (`profile.attack` & `profile.defense`) into the 16-bit
 * `buttons` bitmask + 7-bit analog sprint pressure so the Rust `PossessionContext` state machine
 * resolves Attacking / Defending / LooseBall deterministically on every 60 Hz tick.
 */
function mapPhysicalToSimInput(phys, prof = controlProfile, isAttacking = true) {
  // Pure implementation in ./control_profile.js (both maps OR'd; shared pass-family
  // bindings reported in `ctxPassMask` for the Two-Button context resolver).
  return mapPhysicalToSimInputPure(phys, prof, isAttacking);
}

function restoreKickModifiers(buttons, sample) {
  const { chipRun, finesse } = controlProfile.attack;
  if (chipRun && sample.buttons[chipRun]) buttons[chipRun] = true;
  if (finesse && sample.buttons[finesse]) buttons[finesse] = true;
  // A retro L shoulder supplies both LB and LT. Dropping LT here would
  // turn its chip into a power shot when the profile synthesizes finesse.
  if (sample.isSnesMode && sample.buttons.lb && sample.buttons.lt) buttons.lt = true;
}

function sampleRawGamepad(logicalSlot, isAttacking = true, gameplay = false) {
  const edge = gameplay && padEdges[logicalSlot];
  const phys = gameplay ? edge?.sample : samplePhysicalGamepad(logicalSlot);
  if (!phys) return null;
  const releaseAim = isAttacking && !phys.lx && !phys.ly && edge?.heldAim;
  if (edge?.pending?.size || edge?.flick || releaseAim) {
    const buttons = { ...phys.buttons };
    for (const key of edge.pending) buttons[key] = true;
    if (edge.repress) buttons[edge.repress] = false;
    // Keep the stick and shoulders that actually overlapped a short kick.
    // A later non-neutral stick can still redirect it before the tick.
    let { lx, ly } = releaseAim || phys;
    let kick = edge.kick;
    if (isAttacking && edge.fakeStart && kick?.key === controlProfile.attack.pass && edge.pending.has(kick.key)) {
      // The simulation cancels an existing charge on the next Pass edge.
      edge.nextPass = kick;
      buttons[kick.key] = false;
      kick = edge.fakeStart;
      buttons[kick.key] = true;
    }
    if (kick && buttons[kick.key] && kick.key !== edge.repress) {
      if (!lx && !ly) ({ lx, ly } = kick.sample);
      if (isAttacking || !phys.buttons[kick.key]) restoreKickModifiers(buttons, kick.sample);
    }
    return mapPhysicalToSimInput({ ...phys, ...edge.flick, lx, ly, buttons }, controlProfile, isAttacking);
  }
  return mapPhysicalToSimInput(phys, controlProfile, isAttacking);
}

function isPadInputActive(gp) {
  return Boolean(
    gp &&
      (gp.mx !== 0 ||
        gp.my !== 0 ||
        gp.ax !== 0 ||
        gp.ay !== 0 ||
        gp.btns !== 0 ||
        gp.ctxPassMask ||
        gp.start ||
        gp.select)
  );
}

function samplePhysicalKeyboardP1(allowArrows) {
  let lx = 0;
  let ly = 0;
  if (keysDown.has("KeyA") || (allowArrows && keysDown.has("ArrowLeft"))) lx -= 1;
  if (keysDown.has("KeyD") || (allowArrows && keysDown.has("ArrowRight"))) lx += 1;
  if (keysDown.has("KeyW") || (allowArrows && keysDown.has("ArrowUp"))) ly -= 1;
  if (keysDown.has("KeyS") || (allowArrows && keysDown.has("ArrowDown"))) ly += 1;
  if (lx !== 0 && ly !== 0) {
    lx *= Math.SQRT1_2;
    ly *= Math.SQRT1_2;
  }
  const rt = keysDown.has("ShiftLeft") || keysDown.has("ShiftRight");
  const lt = keysDown.has("KeyF");
  return {
    lx,
    ly,
    rx: 0,
    ry: 0,
    ltValue: lt ? 1.0 : 0.0,
    rtValue: rt ? 1.0 : 0.0,
    isSnesMode: false,
    buttons: {
      south: keysDown.has("Space") || keysDown.has("KeyJ"),
      east: keysDown.has("KeyL") || keysDown.has("Enter"),
      west: keysDown.has("KeyU") || keysDown.has("KeyC"),
      north: keysDown.has("KeyK"),
      lb: keysDown.has("KeyQ"),
      rb: keysDown.has("KeyE"),
      lt,
      rt,
      select: keysDown.has("KeyZ"),
      start: false,
      l3: false,
      r3: false,
    },
    id: "keyboard-p1",
    rawPad: null,
  };
}

// Capture only the first tick of a kick. Later stick input can still
// redirect it and normal releases must never extend the charge.
const keyboardKicks = [null, null, null];
function mapKeyboardInput(phys, seat, isAttacking) {
  const kick = keyboardKicks[seat];
  if (isAttacking && kick && phys.buttons[kick.key]) {
    if (!phys.lx && !phys.ly) ({ lx: phys.lx, ly: phys.ly } = kick.sample);
    restoreKickModifiers(phys.buttons, kick.sample);
  }
  return mapPhysicalToSimInput(phys, controlProfile, isAttacking);
}

function samplePrimaryHumanInput(allowArrows, isAttacking = true) {
  // In 1P modes (`allowArrows === true`), respond to WHICHEVER connected controller is being used!
  if (allowArrows) {
    const pads = getConnectedPads();
    for (let i = 0; i < pads.length; i++) {
      const gpAny = sampleRawGamepad(i, isAttacking, true);
      if (isPadInputActive(gpAny)) {
        lastPrimaryInputKind = "pad";
        lastPrimaryPadIndex = i;
        return gpAny;
      }
    }
  } else {
    const gp = sampleRawGamepad(0, isAttacking, true);
    if (isPadInputActive(gp)) {
      lastPrimaryInputKind = "pad";
      lastPrimaryPadIndex = 0;
      return gp;
    }
  }

  // Route P1 keyboard through Layer 2 ControlProfile so Classic / Alternate / Two-Button / Custom
  // presets immediately govern keyboard controls too!
  // (C is a second physical alias of West — no key is hardwired to a gameplay bit.)
  const mapped = mapKeyboardInput(samplePhysicalKeyboardP1(allowArrows), 1, isAttacking);
  if (isPadInputActive(mapped)) lastPrimaryInputKind = "keyboard";
  return mapped;
}

function sampleSecondaryHumanInput(isAttacking = true) {
  const gp2 = sampleRawGamepad(1, isAttacking, true);
  if (isPadInputActive(gp2)) return gp2;
  return mapKeyboardInput(samplePhysicalKeyboardP2(), 2, isAttacking);
}

function samplePhysicalKeyboardP2() {

  let lx = 0;
  let ly = 0;
  if (keysDown.has("ArrowLeft")) lx -= 1;
  if (keysDown.has("ArrowRight")) lx += 1;
  if (keysDown.has("ArrowUp")) ly -= 1;
  if (keysDown.has("ArrowDown")) ly += 1;
  if (lx !== 0 && ly !== 0) {
    lx *= Math.SQRT1_2;
    ly *= Math.SQRT1_2;
  }
  const rt = keysDown.has("ControlRight") || keysDown.has("RightControl");
  const lt = keysDown.has("Numpad7");
  return {
    lx,
    ly,
    rx: 0,
    ry: 0,
    ltValue: lt ? 1.0 : 0.0,
    rtValue: rt ? 1.0 : 0.0,
    isSnesMode: false,
    buttons: {
      south: keysDown.has("Numpad1") || keysDown.has("Period"),
      east: keysDown.has("Numpad2") || keysDown.has("Slash"),
      west: keysDown.has("Numpad4"),
      north: keysDown.has("Numpad3"),
      lb: keysDown.has("Comma"),
      rb: keysDown.has("Numpad9"),
      lt,
      rt,
      select: keysDown.has("Numpad0"),
      start: false,
      l3: false,
      r3: false,
    },
    id: "keyboard-p2",
    rawPad: null,
  };
}

function rebindControlProfileAction(context, actionKey, newPhys) {
  // Collision auto-swap lives in control_profile.js (`null` unbinds an action).
  if (!rebindProfileAction(controlProfile, context, actionKey, newPhys)) return;
  saveControlProfile();
  enqueueControlSettingsSync();
}

function stepInteractiveRebindCapture() {
  if (!rebindState) return;
  const pads = getConnectedPads();
  if (!pads.length) return;

  let anyHeld = false;
  let capturedKey = null;
  for (let i = 0; i < pads.length; i++) {
    const phys = samplePhysicalGamepad(i);
    if (!phys) continue;
    for (const key of PHYSICAL_BINDABLE_INPUTS) {
      if (phys.buttons[key]) {
        anyHeld = true;
        if (!capturedKey) capturedKey = key;
      }
    }
  }

  if (rebindState.waitingRelease) {
    if (!anyHeld) rebindState.waitingRelease = false;
    return;
  }

  if (capturedKey) {
    rebindControlProfileAction(rebindState.context, rebindState.actionKey, capturedKey);
    rebindState = null;
    const banner = document.getElementById("rebind-capture-banner");
    if (banner) banner.hidden = true;
    syncControlSettingsUi();
    GameAudio.uiConfirm();
  }
}

// Update live Controller Visualizer when on SCREEN_CONTROLLERS (merges P1 & P2 so testing either pad lights immediately!)
function updateControllerVisualizer() {
  if (currentScreen !== "controllers") return;
  if (calibState) {
    stepPadCalibrationWizard();
  } else if (rebindState) {
    stepInteractiveRebindCapture();
  }

  const pads = getConnectedPads();
  let activeGp = sampleRawGamepad(0);
  for (let i = 0; i < pads.length; i++) {
    const candidate = sampleRawGamepad(i);
    if (isPadInputActive(candidate)) {
      activeGp = candidate;
      break;
    }
  }

  const lDot = document.getElementById("vis-lstick");
  const rDot = document.getElementById("vis-rstick");
  const kLx = keysDown.has("KeyD") || keysDown.has("ArrowRight") ? 1 : keysDown.has("KeyA") || keysDown.has("ArrowLeft") ? -1 : 0;
  const kLy = keysDown.has("KeyS") || keysDown.has("ArrowDown") ? 1 : keysDown.has("KeyW") || keysDown.has("ArrowUp") ? -1 : 0;
  const lx = activeGp && (activeGp.lx !== 0 || activeGp.ly !== 0) ? activeGp.lx : kLx;
  const ly = activeGp && (activeGp.lx !== 0 || activeGp.ly !== 0) ? activeGp.ly : kLy;
  const rx = activeGp ? activeGp.rx : 0;
  const ry = activeGp ? activeGp.ry : 0;

  lDot.style.transform = `translate(calc(-50% + ${lx * 19}px), calc(-50% + ${ly * 19}px))`;
  rDot.style.transform = `translate(calc(-50% + ${rx * 19}px), calc(-50% + ${ry * 19}px))`;

  document.getElementById("vis-btn-south").classList.toggle("lit", Boolean((activeGp && activeGp.south) || keysDown.has("Space") || keysDown.has("KeyJ")));
  document.getElementById("vis-btn-east").classList.toggle("lit", Boolean((activeGp && activeGp.east) || keysDown.has("KeyL") || keysDown.has("Enter")));
  document.getElementById("vis-btn-west").classList.toggle("lit", Boolean((activeGp && activeGp.west) || keysDown.has("KeyU")));
  document.getElementById("vis-btn-north").classList.toggle("lit", Boolean((activeGp && activeGp.north) || keysDown.has("KeyK")));

  const l1El = document.getElementById("vis-btn-l1");
  const r1El = document.getElementById("vis-btn-r1");
  const l2El = document.getElementById("vis-btn-l2");
  const r2El = document.getElementById("vis-btn-r2");
  const ltFill = document.getElementById("vis-trig-lt-fill");
  const rtFill = document.getElementById("vis-trig-rt-fill");
  const selEl = document.getElementById("vis-btn-select");
  const stEl = document.getElementById("vis-btn-start");
  const ltPct = Math.round(((activeGp && activeGp.ltValue) || (keysDown.has("KeyF") ? 1 : 0)) * 100);
  const rtPct = Math.round(((activeGp && activeGp.rtValue) || (keysDown.has("ShiftLeft") || keysDown.has("ShiftRight") ? 1 : 0)) * 100);
  if (l1El) l1El.classList.toggle("lit", Boolean((activeGp && activeGp.l1) || keysDown.has("KeyQ")));
  if (r1El) r1El.classList.toggle("lit", Boolean((activeGp && activeGp.r1) || keysDown.has("KeyE")));
  if (l2El) l2El.classList.toggle("lit", ltPct > 10);
  if (r2El) r2El.classList.toggle("lit", rtPct > 10);
  if (ltFill) ltFill.style.width = `${ltPct}%`;
  if (rtFill) rtFill.style.width = `${rtPct}%`;
  if (selEl) selEl.classList.toggle("lit", Boolean((activeGp && activeGp.select) || keysDown.has("KeyZ")));
  if (stEl) stEl.classList.toggle("lit", Boolean(activeGp && activeGp.start));

  const rawEl = document.getElementById("vis-raw-readout");
  if (rawEl) {
    if (activeGp && activeGp.rawPad) {
      const p = activeGp.rawPad;
      const pressedBtns = [];
      for (let i = 0; i < p.buttons.length; i++) {
        if (p.buttons[i] && (p.buttons[i].pressed || p.buttons[i].value > 0.4)) pressedBtns.push(`B${i}`);
      }
      const mvStr =
        activeGp.mx !== 0 || activeGp.my !== 0 ? `LS(${activeGp.mx},${activeGp.my}) ` : "";
      const trigStr = rtPct > 10 ? `RT:${rtPct}% ` : "";
      const axStr =
        p.axes && p.axes.length >= 2
          ? `AX(${Number(p.axes[0] || 0).toFixed(1)},${Number(p.axes[1] || 0).toFixed(1)})`
          : "";
      rawEl.textContent = pressedBtns.length
        ? `PRESSED: ${pressedBtns.join("+")} ${trigStr}${mvStr}${axStr}`.trim()
        : `READY · ${trigStr}${mvStr}${axStr || "IDLE"}`.trim();
    } else {
      rawEl.textContent = "RAW: IDLE";
    }
  }
}

// --- Console Keyboard & Gamepad Screen Navigation ---

function updateFocusedHubBlade(newIdx) {
  const blades = Array.from(document.querySelectorAll(".hub-blade"));
  if (!blades.length) return;
  focusedBladeIdx = (newIdx + blades.length) % blades.length;
  blades.forEach((b, i) => b.classList.toggle("focused", i === focusedBladeIdx));
  GameAudio.uiTick(480);
}

function updateFocusedPreMatchRow(newIdx) {
  const rows = Array.from(document.querySelectorAll("#screen-prematch .pm-setting-row"));
  if (!rows.length) return;
  pmFocusedRowIdx = (newIdx + rows.length) % rows.length;
  rows.forEach((r, i) => r.classList.toggle("pad-focused", i === pmFocusedRowIdx));
}

function stepFocusedPreMatchRow(dir) {
  const pairs = [
    ["pm-side-prev", "pm-side-next"],
    ["pm-fmt-prev", "pm-fmt-next"],
    ["pm-dur-prev", "pm-dur-next"],
    ["pm-diff-prev", "pm-diff-next"],
    ["pm-cam-prev", "pm-cam-next"],
    ["pm-wx-prev", "pm-wx-next"],
    ["pm-sw-prev", "pm-sw-next"],
    ["pm-preset-prev", "pm-preset-next"],
    ["pm-def-prev", "pm-def-next"],
  ];
  const pair = pairs[pmFocusedRowIdx];
  if (!pair) return;
  const btn = document.getElementById(dir < 0 ? pair[0] : pair[1]);
  if (btn && !btn.disabled) btn.click();
}

function triggerHubBlade(navKey) {
  GameAudio.uiConfirm();
  if (navKey === "prematch-exhibition") {
    pendingOfficialFixture = null;
    navigateTo("prematch");
  } else {
    navigateTo(navKey);
  }
}

window.addEventListener("pointerdown", () => GameAudio.ensureCtx(), { once: true });

window.addEventListener("keydown", (ev) => {
  if (document.activeElement && ["SELECT", "INPUT", "TEXTAREA"].includes(document.activeElement.tagName)) {
    return;
  }
  GameAudio.ensureCtx();
  if (currentScreen === "match" && !paused && !replayActive) {
    if (!ev.repeat) keyChanges.push({ at: ev.timeStamp, code: ev.code, down: true });
  } else {
    keysDown.add(ev.code);
  }

  if (currentScreen === "title") {
    if (["Enter", "Space"].includes(ev.code)) {
      ev.preventDefault();
      GameAudio.uiConfirm();
      navigateTo("menu");
    }
    return;
  }

  if (currentScreen === "menu") {
    if (ev.code === "ArrowDown" || ev.code === "KeyS") {
      ev.preventDefault();
      updateFocusedHubBlade(focusedBladeIdx + 1);
    } else if (ev.code === "ArrowUp" || ev.code === "KeyW") {
      ev.preventDefault();
      updateFocusedHubBlade(focusedBladeIdx - 1);
    } else if (ev.code === "Enter" || ev.code === "Space") {
      ev.preventDefault();
      const blades = document.querySelectorAll(".hub-blade");
      const active = blades[focusedBladeIdx];
      if (active) triggerHubBlade(active.getAttribute("data-nav"));
    }
    return;
  }

  if (currentScreen === "prematch") {
    if (ev.code === "Escape") {
      ev.preventDefault();
      GameAudio.uiTick(360);
      navigateTo(pendingOfficialFixture ? "season" : "menu");
    } else if (ev.code === "ArrowDown") {
      ev.preventDefault();
      updateFocusedPreMatchRow(pmFocusedRowIdx + 1);
      GameAudio.uiTick(460);
    } else if (ev.code === "ArrowUp") {
      ev.preventDefault();
      updateFocusedPreMatchRow(pmFocusedRowIdx - 1);
      GameAudio.uiTick(460);
    } else if (ev.code === "ArrowLeft") {
      ev.preventDefault();
      stepFocusedPreMatchRow(-1);
    } else if (ev.code === "ArrowRight") {
      ev.preventDefault();
      stepFocusedPreMatchRow(1);
    } else if (ev.code === "KeyY") {
      ev.preventDefault();
      activeSquadClub = SIDE_MODES[pmSideIdx].id === "away_vs_cpu" ? pmAwayClub : pmHomeClub;
      navigateTo("squad");
    } else if (ev.code === "Enter") {
      ev.preventDefault();
      launchSelectedMatch();
    }
    return;
  }

  if (currentScreen === "squad" || currentScreen === "season" || currentScreen === "controllers") {
    if (ev.code === "Escape") {
      ev.preventDefault();
      if (calibState) {
        calibState = null;
        const banner = document.getElementById("pad-calib-banner");
        if (banner) banner.hidden = true;
        return;
      }
      GameAudio.uiTick(360);
      navigateTo(currentScreen === "squad" && previousScreen === "prematch" ? "prematch" : "menu");
    }
    return;
  }

  // Live Match Keys
  if (currentScreen === "match") {
    if (ev.code === "Escape") {
      ev.preventDefault();
      if (replayActive) {
        exitInstantReplay();
      } else if (!fulltimeShown) {
        togglePauseModal();
      }
      return;
    }
    if (ev.code === "Tab") {
      ev.preventDefault();
      toggleInstantReplay();
      return;
    }
    if (ev.code === "KeyV") {
      ev.preventDefault();
      cycleMatchCamera();
      return;
    }
    if (ev.code === "KeyM") {
      ev.preventDefault();
      cycleMatchWeather();
      return;
    }
    if (ev.code === "Minus" || ev.code === "NumpadSubtract") {
      ev.preventDefault();
      engine3d.adjustZoom(0.08);
      GameAudio.uiTick(440);
      return;
    }
    if (ev.code === "Equal" || ev.code === "NumpadAdd") {
      ev.preventDefault();
      engine3d.adjustZoom(-0.08);
      GameAudio.uiTick(560);
      return;
    }
    if (["Space", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(ev.code)) {
      ev.preventDefault();
    }
  }
});

window.addEventListener(
  "wheel",
  (ev) => {
    if (currentScreen === "match" && !paused) {
      engine3d.adjustZoom(ev.deltaY > 0 ? 0.06 : -0.06);
    }
  },
  { passive: true }
);

// A key released before any sim step has read it stays down for that one step, so a quick tap is
// not lost on a slow frame.
function keyboardActionSeat(code) {
  if (/^(Space|Enter|Key[JLKUCQEFZ])$/.test(code)) return 1;
  if (/^(Numpad[0123479]|Comma|Period|Slash)$/.test(code)) return 2;
  return 0;
}
// DOM timestamps share the display clock. Keep the order of transitions
// even when Chrome delivers multiple ticks' worth before one callback.
const keyChanges = [];
const keysUnsampled = new Set();
const keysReleasePending = new Set();

function applyKeyDown(code) {
  if (!keysDown.has(code)) {
    // A separate action supersedes a released tap on this seat only.
    const seat = keyboardActionSeat(code);
    if (seat) {
      for (const released of keysReleasePending) {
        if (keyboardActionSeat(released) !== seat) continue;
        keysDown.delete(released);
        keysReleasePending.delete(released);
        keysUnsampled.delete(released);
      }
    }
    keysUnsampled.add(code);
  }
  keysDown.add(code);
  // Pressed again before the tap's buffered release ran: the key is held now, so it stays down.
  keysReleasePending.delete(code);
}

const keyboardFaces = {
  Space: "south", KeyJ: "south", KeyL: "east", Enter: "east", KeyU: "west", KeyC: "west", KeyK: "north",
  Numpad1: "south", Period: "south", Numpad2: "east", Slash: "east", Numpad4: "west", Numpad3: "north",
};

function sampleKeysThrough(deadline, primaryAttack = false, secondaryAttack = false) {
  if (!keyChanges.length) return;
  let deferred;
  let kept = 0;
  for (const change of keyChanges) {
    const { code, down, at } = change;
    // Preserve a real up edge after a sampled face button. Keep the next
    // press (and its release) for the following tick without delaying
    // movement, modifiers or the other player.
    if (at > deadline || deferred?.has(code)) {
      keyChanges[kept++] = change;
    } else if (down) {
      const { pass, shoot, cross, throughBall } = controlProfile.attack;
      const seat = keyboardActionSeat(code);
      const key = keyboardFaces[code];
      const attacking = seat === 1 ? primaryAttack : secondaryAttack;
      if (pass && key === pass && attacking) {
        for (const prior of keysUnsampled) {
          const face = keyboardFaces[prior];
          if (face && face !== pass && (face === shoot || face === cross) && keyboardActionSeat(prior) === seat) {
            // Keep the pass and its keyup together for the cancellation tick.
            (deferred ??= new Set()).add(code);
            break;
          }
        }
      }
      if (deferred?.has(code)) keyChanges[kept++] = change;
      else {
        const pressed = !keysDown.has(code);
        applyKeyDown(code);
        if (pressed && attacking && key &&
            (key === pass || key === shoot || key === cross || key === throughBall)) {
          const sample = seat === 1 ? samplePhysicalKeyboardP1(SIDE_MODES[pmSideIdx].id !== "local_2p")
            : samplePhysicalKeyboardP2();
          keyboardKicks[seat] = { key, sample };
        }
      }
    } else if (keysUnsampled.has(code)) {
      keysReleasePending.add(code);
    } else if (keysDown.delete(code) && keyboardFaces[code]) {
      (deferred ??= new Set()).add(code);
    }
  }
  keyChanges.length = kept;
}

function resetMatchKeys() {
  sampleKeysThrough(Infinity);
  keyChanges.length = 0;
  releaseSampledKeys();
}
function releaseSampledKeys() {
  for (const code of keysReleasePending) keysDown.delete(code);
  keysReleasePending.clear();
  keyboardKicks[1] = keyboardKicks[2] = null;
  keysUnsampled.clear();
}
window.addEventListener("keyup", (ev) => {
  const inMatch = currentScreen === "match" && !paused && !replayActive;
  if (inMatch) keyChanges.push({ at: ev.timeStamp, code: ev.code, down: false });
  else keysDown.delete(ev.code);
});
window.addEventListener("blur", () => {
  padEdges.length = 0;
  keyChanges.length = 0;
  keysDown.clear();
  keyboardKicks[1] = keyboardKicks[2] = null;
  keysUnsampled.clear();
  keysReleasePending.clear();
});

function sampleAnyMenuGamepad() {
  const pads = getConnectedPads();
  let chosen = null;
  let anyStart = false;
  let anySelect = false;
  // Live play needs only pause/replay edges here. The simulation resolves
  // each side's bindings below, after applying the input timestamp.
  const live = currentScreen === "match" && !paused;
  for (let i = 0; i < pads.length; i++) {
    const gp = live ? samplePhysicalGamepad(i)?.buttons : sampleRawGamepad(i);
    if (!gp) continue;
    if (gp.start) anyStart = true;
    if (gp.select) anySelect = true;
    if (!chosen || (!live && !isPadInputActive(chosen) && isPadInputActive(gp))) {
      chosen = gp;
    }
  }
  if (!chosen) return null;
  return { ...chosen, start: anyStart, select: anySelect };
}

function pollGamepadMenuActions(nowMs) {
  if ((calibState || rebindState) && currentScreen === "controllers") return; // Don't navigate screens while calibrating or rebinding buttons!
  const gp = sampleAnyMenuGamepad();
  if (!gp) {
    prevStartBtn = false;
    prevSelectBtn = false;
    return;
  }

  const startEdge = gp.start && !prevStartBtn;
  const selectEdge = gp.select && !prevSelectBtn;
  prevStartBtn = gp.start;
  prevSelectBtn = gp.select;

  if (currentScreen === "title") {
    if (startEdge || gp.south || gp.east) {
      GameAudio.ensureCtx();
      prevPadNavTick = nowMs + 340;
      GameAudio.uiConfirm();
      navigateTo("menu");
    }
    return;
  }

  if (currentScreen === "match") {
    if (startEdge && !fulltimeShown) {
      if (replayActive) exitInstantReplay();
      else togglePauseModal();
    } else if (selectEdge && paused && !fulltimeShown) {
      toggleInstantReplay();
    } else if (paused && !replayActive && nowMs >= prevPadNavTick) {
      if (gp.south || gp.east) {
        prevPadNavTick = nowMs + 300;
        togglePauseModal();
      }
    }
    return;
  }

  if (nowMs < prevPadNavTick) return;

  if (currentScreen === "menu") {
    if (gp.ly > 0.55) {
      prevPadNavTick = nowMs + 210;
      updateFocusedHubBlade(focusedBladeIdx + 1);
    } else if (gp.ly < -0.55) {
      prevPadNavTick = nowMs + 210;
      updateFocusedHubBlade(focusedBladeIdx - 1);
    } else if (gp.south || startEdge) {
      prevPadNavTick = nowMs + 320;
      const active = document.querySelectorAll(".hub-blade")[focusedBladeIdx];
      if (active) triggerHubBlade(active.getAttribute("data-nav"));
    }
  } else if (currentScreen === "prematch") {
    updateFocusedPreMatchRow(pmFocusedRowIdx);
    if (gp.ly > 0.55) {
      prevPadNavTick = nowMs + 200;
      updateFocusedPreMatchRow(pmFocusedRowIdx + 1);
      GameAudio.uiTick(460);
    } else if (gp.ly < -0.55) {
      prevPadNavTick = nowMs + 200;
      updateFocusedPreMatchRow(pmFocusedRowIdx - 1);
      GameAudio.uiTick(460);
    } else if (gp.lx < -0.55) {
      prevPadNavTick = nowMs + 220;
      stepFocusedPreMatchRow(-1);
    } else if (gp.lx > 0.55) {
      prevPadNavTick = nowMs + 220;
      stepFocusedPreMatchRow(1);
    } else if (gp.l1) {
      prevPadNavTick = nowMs + 250;
      const b = document.getElementById("pm-home-next");
      if (b && !b.disabled) b.click();
    } else if (gp.r1) {
      prevPadNavTick = nowMs + 250;
      const b = document.getElementById("pm-away-next");
      if (b && !b.disabled) b.click();
    } else if (gp.south || startEdge) {
      prevPadNavTick = nowMs + 350;
      launchSelectedMatch();
    } else if (gp.east) {
      prevPadNavTick = nowMs + 320;
      navigateTo(pendingOfficialFixture ? "season" : "menu");
    } else if (gp.north || gp.west) {
      prevPadNavTick = nowMs + 320;
      activeSquadClub = SIDE_MODES[pmSideIdx].id === "away_vs_cpu" ? pmAwayClub : pmHomeClub;
      navigateTo("squad");
    }
  } else if (currentScreen === "controllers") {
    // On Controllers Live Tester, hold SELECT + press START (or vice versa) to return to Main Menu so A/East stays testable!
    if ((gp.start && selectEdge) || (gp.select && startEdge)) {
      prevPadNavTick = nowMs + 320;
      navigateTo("menu");
    }
  } else if (gp.east) {
    prevPadNavTick = nowMs + 320;
    navigateTo("menu");
  } else if (currentScreen === "season") {
    browseSeason(gp, nowMs);
  }
}

// Only operate view controls. A held menu button must never start a
// fixture, advance a cup or confirm a commissioner action.
function browseSeason(gp, nowMs) {
  const horizontal = Math.abs(gp.lx) > 0.55;
  const vertical = Math.abs(gp.ly) > 0.55;
  if (!gp.l1 && !gp.r1 && !gp.l2 && !gp.r2 && !horizontal && !vertical) return;
  const pane = document.querySelector(".season-pane:not([hidden])");
  if (!pane) return;
  const scroller = pane.querySelector(".console-table-wrap") || pane;
  const cycle = (selector, direction) => {
    const buttons = [...document.querySelectorAll(selector)];
    const i = buttons.findIndex(btn => btn.classList.contains("active"));
    const next = buttons[(i + direction + buttons.length) % buttons.length];
    next.click();
    next.scrollIntoView({ block: "nearest", inline: "nearest" });
  };
  prevPadNavTick = nowMs + 240;
  if (gp.l1 || gp.r1) {
    if (gp.l1 !== gp.r1) cycle(".season-tab", gp.r1 ? 1 : -1);
    return;
  }
  if (vertical && Math.abs(gp.ly) >= Math.abs(gp.lx)) {
    scroller.scrollTop += Math.sign(gp.ly) * Math.max(48, scroller.clientHeight * 0.65);
    prevPadNavTick = nowMs + 160;
    return;
  }
  const month = pane.id === "spane-football" && !footballMonth.hidden && (gp.l2 || gp.r2);
  if (!month && !horizontal) return;
  const direction = month ? Number(gp.r2) - Number(gp.l2) : Math.sign(gp.lx);
  if (!direction) return;
  if (pane.id === "spane-fixtures") {
    cycle(".comp-pill", direction);
  } else {
    const select = month ? footballMonth : pane.querySelector("#players-view, #league-view, #football-feed");
    if (!select || select.disabled || !select.length) return;
    select.selectedIndex = (select.selectedIndex + direction + select.length) % select.length;
    select.dispatchEvent(new Event("change"));
  }
  scroller.scrollTop = 0;
}

// --- Background Attract Match & Match Session Lifecycle ---

function _mkOfflineAttrs(pace, drib, pass, shoot, tackle, pos, str, gk) {
  return {
    pace,
    acceleration: pace,
    dribbling: drib,
    passing: pass,
    shooting: shoot,
    tackling: tackle,
    positioning: pos,
    stamina: 85,
    strength: str,
    goalkeeping: gk,
  };
}

const OFFLINE_2026_CLUBS = {
  "man-utd": {
    club_id: "man-utd",
    club_name: "Manchester United",
    short_name: "MUN",
    primary_color: "#DA291C",
    secondary_color: "#FFFFFF",
    formation_5v5: "1-2-1",
    formation_11v11: "4-3-3",
    squad: [
      { footballer_id: "mun-gk-2", name: "S. Lammens", shirt_number: 1, role: "Goalkeeper", attributes: _mkOfflineAttrs(56, 48, 80, 35, 42, 81, 76, 82) },
      { footballer_id: "mun-def-1", name: "L. Martinez", shirt_number: 6, role: "Defender", attributes: _mkOfflineAttrs(77, 70, 83, 60, 86, 86, 82, 15) },
      { footballer_id: "mun-mid-1", name: "K. Mainoo", shirt_number: 37, role: "Midfielder", attributes: _mkOfflineAttrs(80, 86, 84, 75, 78, 82, 72, 12) },
      { footballer_id: "mun-mid-2", name: "B. Fernandes", shirt_number: 8, role: "Midfielder", attributes: _mkOfflineAttrs(76, 85, 90, 86, 70, 84, 72, 12) },
      { footballer_id: "mun-fwd-4", name: "M. Cunha", shirt_number: 10, role: "Forward", attributes: _mkOfflineAttrs(86, 87, 82, 84, 44, 85, 79, 10) },
      { footballer_id: "mun-def-2", name: "D. Dalot", shirt_number: 2, role: "Defender", attributes: _mkOfflineAttrs(85, 72, 79, 60, 80, 80, 77, 15) },
      { footballer_id: "mun-def-3", name: "M. de Ligt", shirt_number: 4, role: "Defender", attributes: _mkOfflineAttrs(74, 68, 75, 58, 85, 85, 88, 15) },
      { footballer_id: "mun-def-5", name: "L. Yoro", shirt_number: 15, role: "Defender", attributes: _mkOfflineAttrs(83, 70, 78, 56, 84, 84, 82, 15) },
      { footballer_id: "mun-mid-4", name: "Y. Tielemans", shirt_number: 18, role: "Midfielder", attributes: _mkOfflineAttrs(71, 82, 86, 80, 75, 82, 74, 12) },
      { footballer_id: "mun-fwd-5", name: "B. Mbeumo", shirt_number: 19, role: "Forward", attributes: _mkOfflineAttrs(89, 85, 80, 85, 44, 85, 77, 10) },
      { footballer_id: "mun-fwd-6", name: "B. Sesko", shirt_number: 30, role: "Forward", attributes: _mkOfflineAttrs(88, 80, 73, 84, 44, 85, 86, 10) },
    ],
  },
  arsenal: {
    club_id: "arsenal",
    club_name: "Arsenal",
    short_name: "ARS",
    primary_color: "#EF0107",
    secondary_color: "#FFFFFF",
    formation_5v5: "1-2-1",
    formation_11v11: "4-3-3",
    squad: [
      { footballer_id: "ars-gk-1", name: "D. Raya", shirt_number: 1, role: "Goalkeeper", attributes: _mkOfflineAttrs(56, 48, 85, 35, 42, 87, 76, 88) },
      { footballer_id: "ars-def-1", name: "W. Saliba", shirt_number: 2, role: "Defender", attributes: _mkOfflineAttrs(84, 72, 82, 58, 90, 90, 87, 15) },
      { footballer_id: "ars-mid-1", name: "D. Rice", shirt_number: 41, role: "Midfielder", attributes: _mkOfflineAttrs(80, 83, 86, 78, 89, 86, 84, 12) },
      { footballer_id: "ars-mid-2", name: "M. Odegaard", shirt_number: 8, role: "Midfielder", attributes: _mkOfflineAttrs(79, 90, 91, 84, 68, 85, 70, 12) },
      { footballer_id: "ars-fwd-1", name: "B. Saka", shirt_number: 7, role: "Forward", attributes: _mkOfflineAttrs(89, 90, 86, 87, 48, 86, 76, 10) },
      { footballer_id: "ars-def-3", name: "Gabriel", shirt_number: 6, role: "Defender", attributes: _mkOfflineAttrs(78, 68, 76, 62, 88, 88, 89, 15) },
      { footballer_id: "ars-def-5", name: "R. Calafiori", shirt_number: 33, role: "Defender", attributes: _mkOfflineAttrs(81, 76, 83, 64, 85, 85, 83, 15) },
      { footballer_id: "ars-def-4", name: "J. Timber", shirt_number: 12, role: "Defender", attributes: _mkOfflineAttrs(84, 78, 82, 60, 84, 84, 80, 15) },
      { footballer_id: "ars-mid-4", name: "B. Guimaraes", shirt_number: 39, role: "Midfielder", attributes: _mkOfflineAttrs(77, 85, 87, 79, 84, 84, 78, 12) },
      { footballer_id: "ars-fwd-4", name: "E. Eze", shirt_number: 10, role: "Forward", attributes: _mkOfflineAttrs(85, 90, 84, 83, 46, 84, 74, 10) },
      { footballer_id: "ars-fwd-5", name: "V. Gyokeres", shirt_number: 14, role: "Forward", attributes: _mkOfflineAttrs(87, 83, 77, 88, 44, 87, 88, 10) },
    ],
  },
};

function buildOffline2026Snapshot(formatName, seed, halfTicks, homeCtrl, awayCtrl, homeClubId, awayClubId) {
  const is11 = formatName === "11v11";
  const rosters = (latestOverview && latestOverview.rosters) || {};
  const buildSide = (cid, fallbackKey) => {
    const r = rosters[cid];
    if (r && Array.isArray(r.squad) && r.squad.length >= 5) {
      const clean = (m) => ({
        footballer_id: m.footballer_id,
        name: m.name,
        shirt_number: m.shirt_number,
        role: m.role,
        attributes: m.attributes,
      });
      const starters = is11
        ? r.squad.slice(0, 11).map(clean)
        : r.squad.filter((m) => m.selected_5v5).slice(0, 5).map(clean);
      const stIds = new Set(starters.map((m) => m.footballer_id));
      const substitutes = r.squad.filter((m) => !stIds.has(m.footballer_id)).map(clean);
      return {
        club_id: r.club_id,
        club_name: r.name,
        short_name: r.short_name,
        primary_color: r.primary_color,
        secondary_color: r.secondary_color,
        formation: is11 ? r.formation_11v11 : r.formation_5v5,
        starters,
        substitutes,
      };
    }
    const fb = OFFLINE_2026_CLUBS[cid] || OFFLINE_2026_CLUBS[fallbackKey];
    const count = is11 ? 11 : 5;
    return {
      club_id: fb.club_id,
      club_name: fb.club_name,
      short_name: fb.short_name,
      primary_color: fb.primary_color,
      secondary_color: fb.secondary_color,
      formation: is11 ? fb.formation_11v11 : fb.formation_5v5,
      starters: fb.squad.slice(0, count),
      substitutes: fb.squad.slice(count),
    };
  };

  return {
    fixture_id: "offline-2026-27",
    gameplay_version: "0.1.10-5v5",
    seed,
    format: is11
      ? {
          name: "11v11",
          players_per_side: 11,
          pitch_length_mm: 105000,
          pitch_width_mm: 68000,
          goal_width_mm: 7320,
          goal_height_mm: 2440,
          penalty_box_depth_mm: 16500,
          penalty_box_width_mm: 40320,
          center_circle_radius_mm: 9150,
        }
      : {
          name: "5v5",
          players_per_side: 5,
          pitch_length_mm: 63700,
          pitch_width_mm: 46600,
          goal_width_mm: 7320,
          goal_height_mm: 2440,
          penalty_box_depth_mm: 11500,
          penalty_box_width_mm: 26000,
          center_circle_radius_mm: 6500,
        },
    rules: {
      half_duration_ticks: halfTicks,
      offsides_enabled: true,
      fouls_enabled: true,
      extra_time_enabled: false,
      home_controller: homeCtrl,
      away_controller: awayCtrl,
    },
    home: buildSide(homeClubId || "man-utd", "man-utd"),
    away: buildSide(awayClubId || "arsenal", "arsenal"),
  };
}

async function startAttractBackgroundMatch() {
  if (!wasm || attractRestartInFlight) return;
  attractRestartInFlight = true;
  const seq = ++matchSessionSeq;
  isAttractMatch = true;
  activeOfficialSession = null;
  paused = false;
  fulltimeShown = false;

  const seedLo = 20261121;
  try {
    try {
      const data = await fetchMenuJson("/api/exhibition/snapshot", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          world_id: activeWorldId,
          home_club_id: "liverpool",
          away_club_id: "man-utd",
          format_name: "5v5",
          half_duration_ticks: 14400,
          home_controller: { kind: "Cpu", difficulty: "WorldClass" },
          away_controller: { kind: "Cpu", difficulty: "WorldClass" },
          seed: seedLo,
        }),
      });
      if (seq !== matchSessionSeq || !isAttractMatch || currentScreen === "match") return;
      if (data) {
        wasmWriteInputText(JSON.stringify(data.snapshot));
        if (wasm.sim_init_from_snapshot_json()) {
          currentSnapshot = data.snapshot;
          engine3d.loadSnapshotScene(currentSnapshot);
          resetSimInterpState();
          return;
        }
      }
    } catch (_e) {
      // Offline 2026–27 snapshot fallback
    }

    if (seq !== matchSessionSeq || !isAttractMatch || currentScreen === "match") return;
    const offlineSnap = buildOffline2026Snapshot(
      "5v5",
      seedLo,
      14400,
      { kind: "Cpu", difficulty: "WorldClass" },
      { kind: "Cpu", difficulty: "WorldClass" },
      "man-utd",
      "arsenal"
    );
    wasmWriteInputText(JSON.stringify(offlineSnap));
    if (wasm.sim_init_from_snapshot_json()) {
      currentSnapshot = offlineSnap;
      engine3d.loadSnapshotScene(currentSnapshot);
      resetSimInterpState();
    }
  } finally {
    attractRestartInFlight = false;
  }
}

function getAvailableClubOrder() {
  const rosters = latestOverview && latestOverview.rosters;
  if (rosters && typeof rosters === "object") {
    const clubIds = Object.keys(rosters);
    if (clubIds.length > 0) {
      return CLUB_ORDER.filter((c) => clubIds.includes(c)).concat(
        clubIds.filter((c) => !CLUB_ORDER.includes(c))
      );
    }
  }
  return Object.keys(OFFLINE_2026_CLUBS);
}

function getClubRosterWithFallback(clubId) {
  const rosters = (latestOverview && latestOverview.rosters) || {};
  if (rosters[clubId]) return rosters[clubId];
  const fb = OFFLINE_2026_CLUBS[clubId];
  if (!fb) return null;
  return {
    club_id: fb.club_id,
    name: fb.club_name,
    short_name: fb.short_name,
    stadium: fb.club_id === "arsenal" ? "Emirates Stadium" : "Old Trafford",
    primary_color: fb.primary_color,
    secondary_color: fb.secondary_color,
    formation_5v5: fb.formation_5v5,
    formation_11v11: fb.formation_11v11,
    squad: fb.squad.map((p, idx) => ({
      ...p,
      overall: Math.round(
        (p.attributes.pace + p.attributes.passing + p.attributes.shooting + p.attributes.positioning) / 4
      ),
      selected_5v5: idx < 5,
      default_starter_5v5: idx < 5,
    })),
  };
}

function getOfficialFixtureRepresentation(fx) {
  const assignments = (latestOverview && latestOverview.assignments) || [];
  const homeClubId = fx.homeClubId || (fx.home_club && fx.home_club.club_id) || fx.home_club_id;
  const awayClubId = fx.awayClubId || (fx.away_club && fx.away_club.club_id) || fx.away_club_id;
  const effective = a => fx.stage !== "league" || a.effective_from_round <= fx.round;
  const homeAsgn = assignments.find(a => a.club_id === homeClubId && effective(a)) || null;
  const awayAsgn = assignments.find(a => a.club_id === awayClubId && effective(a)) || null;
  const homeRep = Boolean(homeAsgn);
  const awayRep = Boolean(awayAsgn);
  const actorId =
    (homeAsgn && homeAsgn.participant_id) ||
    (awayAsgn && awayAsgn.participant_id) ||
    "part-alex";
  return { homeClubId, awayClubId, homeRep, awayRep, actorId };
}

function getAllowedOfficialSideIndices(fx) {
  if (!fx || fx.result_source === "played_vs_friend") return [0, 1, 2, 3];
  const rep = getOfficialFixtureRepresentation(fx);
  if (rep.awayRep && !rep.homeRep) return [1, 3];
  if (rep.homeRep && !rep.awayRep) return [0, 3];
  return [0, 1, 3];
}

function defaultOfficialSideIdx(fx) {
  if (!fx) return 0;
  if (fx.result_source === "played_vs_friend") return 2;
  const rep = getOfficialFixtureRepresentation(fx);
  if (rep.awayRep && !rep.homeRep) return 1;
  return 0;
}

function normalizeOfficialSideIdx(fx, idx) {
  if (!fx) return idx;
  const allowed = getAllowedOfficialSideIndices(fx);
  return allowed.includes(idx) ? idx : defaultOfficialSideIdx(fx);
}

function sideIdxFromSnapshotRules(rules) {
  if (!rules) return pmSideIdx;
  const hHuman = rules.home_controller && rules.home_controller.kind === "Human";
  const aHuman = rules.away_controller && rules.away_controller.kind === "Human";
  if (hHuman && aHuman) return 2;
  if (!hHuman && aHuman) return 1;
  if (hHuman && !aHuman) return 0;
  return 3;
}

function resolvePreMatchControllers() {
  const diff = DIFF_OPTIONS[pmDiffIdx];
  const sideMode = SIDE_MODES[pmSideIdx].id;
  if (sideMode === "local_2p") {
    return {
      homeSpec: { kind: "Human" },
      awaySpec: { kind: "Human" },
      homeCode: 0,
      awayCode: 0,
    };
  }
  if (sideMode === "away_vs_cpu") {
    return {
      homeSpec: { kind: "Cpu", difficulty: diff.name },
      awaySpec: { kind: "Human" },
      homeCode: diff.code,
      awayCode: 0,
    };
  }
  if (sideMode === "cpu_vs_cpu") {
    return {
      homeSpec: { kind: "Cpu", difficulty: diff.name },
      awaySpec: { kind: "Cpu", difficulty: diff.name },
      homeCode: diff.code,
      awayCode: diff.code,
    };
  }
  return {
    homeSpec: { kind: "Human" },
    awaySpec: { kind: "Cpu", difficulty: diff.name },
    homeCode: 0,
    awayCode: diff.code,
  };
}

function setupLiveMatchHud(snapshot, contextLabel) {
  ++matchSessionSeq;
  currentSnapshot = snapshot;
  resetMatchKeys();
  padEdges.length = 0;
  isAttractMatch = false;
  paused = false;
  fulltimeShown = false;
  replayCount = replayHead = 0;
  longestGapMs = lateFrames = 0;
  replayActive = false;
  goalBannerTicks = 0;
  lastShootoutScore = null;
  homePossTicks = 1;
  awayPossTicks = 1;
  lastKnownOwnerSide = -1;
  matchEventsLog = [];
  queuedReservedQueue = [[], []];
  for (const latch of contextPassLatches) latch.bit = 0;
  hudPromptCacheKey = "";
  enqueueControlSettingsSync();
  subsUsedCount = [0, 0];
  subsArmedSlot = null;
  subsSide = SIDE_MODES[pmSideIdx].id === "away_vs_cpu" ? 1 : 0;

  document.getElementById("pause-modal").hidden = true;
  document.getElementById("pause-subs-panel").hidden = true;
  const ctrlPanel = document.getElementById("pause-ctrl-panel");
  if (ctrlPanel) ctrlPanel.hidden = true;
  document.getElementById("pause-modal-card").classList.remove("subs-open", "ctrl-open");
  document.getElementById("fulltime-modal").hidden = true;
  document.getElementById("replay-bar").hidden = true;
  document.getElementById("radar-wrap").hidden = false;
  document.getElementById("goal-banner").hidden = true;
  document.getElementById("verify-banner").hidden = true;
  document.getElementById("hud-home-card").hidden = true;
  document.getElementById("hud-away-card").hidden = true;
  const hKick = document.getElementById("hud-home-kick");
  const aKick = document.getElementById("hud-away-kick");
  if (hKick) hKick.hidden = true;
  if (aKick) aKick.hidden = true;
  syncWeatherLabels();
  syncControlSettingsUi();

  const kits = resolveMatchKits(
    snapshot.home.club_id,
    snapshot.away.club_id,
    snapshot.home.primary_color,
    snapshot.away.primary_color
  );

  setHudText("sb-context", contextLabel);
  setHudText("sb-home-code", snapshot.home.short_name);
  setHudText("sb-away-code", snapshot.away.short_name);
  document.getElementById("sb-home-swatch").style.background = kits.homeOutfield.shirt;
  document.getElementById("sb-away-swatch").style.background = kits.awayOutfield.shirt;

  engine3d.loadSnapshotScene(snapshot);
  resetSimInterpState();
  navigateTo("match");
  GameAudio.playWhistle(false);
}

// Keyboard and controller shortcuts bypass the button's disabled state.
// A delayed response must never replace a later match or reopen one after Back.
let kickoffRequest = null;
async function launchSelectedMatch() {
  if (!wasm || kickoffRequest) return;
  const request = new AbortController();
  kickoffRequest = request;
  const button = document.getElementById("btn-pm-kickoff");
  button.disabled = true;
  const timer = setTimeout(() => request.abort(), pendingOfficialFixture ? 15000 : 4000);
  try {
    await startSelectedMatch(request);
  } catch (error) {
    if (kickoffRequest === request) {
      alert("Could not start the match. Try again.");
    }
  } finally {
    clearTimeout(timer);
    if (kickoffRequest === request) {
      kickoffRequest = null;
      button.disabled = false;
    }
  }
}

async function startSelectedMatch(request) {
  ++matchSessionSeq;
  GameAudio.uiConfirm();

  const fmtName = FORMAT_OPTIONS[pmFmtIdx].id;
  const halfTicks = DURATION_OPTIONS[pmDurIdx].ticks;

  // Official Parallel Season Fixture Session
  if (pendingOfficialFixture) {
    const fx = pendingOfficialFixture;
    pmSideIdx = normalizeOfficialSideIdx(fx, pmSideIdx);
    const ctrls = resolvePreMatchControllers();
    const rep = getOfficialFixtureRepresentation(fx);

    const res = await fetch(`/api/fixtures/${encodeURIComponent(fx.id)}/sessions`, {
      method: "POST", signal: request.signal,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        actor_id: rep.actorId,
        format_name: fmtName,
        half_duration_ticks: halfTicks,
        home_controller: ctrls.homeSpec,
        away_controller: ctrls.awaySpec,
      }),
    });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      if (kickoffRequest === request) alert(err.detail || "Could not start the match. Try again.");
      return;
    }
    const payload = await res.json();
    if (kickoffRequest !== request) return;
    wasmWriteInputText(JSON.stringify(payload.snapshot));
    if (!wasm.sim_init_from_snapshot_json()) {
      alert(`Engine snapshot error: ${wasmReadText()}`);
      return;
    }
    pmSideIdx = sideIdxFromSnapshotRules(payload.snapshot.rules);
    activeOfficialSession = {
      sessionId: payload.session_id,
      world: payload.world_id,
      fixtureId: payload.fixture_id,
      actorId: rep.actorId,
      submitting: false,
      completed: false,
    };
    const etTag = payload.snapshot.rules.extra_time_enabled ? " · ET + PENS" : "";
    setupLiveMatchHud(payload.snapshot, `OFFICIAL ${fx.stageLabel} · ${payload.snapshot.format.name}${etTag}`);
    return;
  }

  const ctrls = resolvePreMatchControllers();

  // Exhibition Kick Off Match
  activeOfficialSession = null;
  const seedLo = (Date.now() & 0x7fffffff) >>> 0;
  try {
    const res = await fetch("/api/exhibition/snapshot", {
      method: "POST", signal: request.signal,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        world_id: activeWorldId,
        home_club_id: pmHomeClub,
        away_club_id: pmAwayClub,
        format_name: fmtName,
        half_duration_ticks: halfTicks,
        home_controller: ctrls.homeSpec,
        away_controller: ctrls.awaySpec,
        seed: seedLo,
      }),
    });
    if (res.ok) {
      const data = await res.json();
      if (kickoffRequest !== request) return;
      wasmWriteInputText(JSON.stringify(data.snapshot));
      if (wasm.sim_init_from_snapshot_json()) {
        setupLiveMatchHud(
          data.snapshot,
          `EXHIBITION · ${data.snapshot.format.name} · ${data.snapshot.home.formation} vs ${data.snapshot.away.formation}`
        );
        return;
      }
    }
  } catch (_e) {
    // Offline 2026–27 snapshot fallback
  }
  if (kickoffRequest !== request) return;

  const offlineSnap = buildOffline2026Snapshot(
    fmtName,
    seedLo,
    halfTicks,
    ctrls.homeSpec,
    ctrls.awaySpec,
    pmHomeClub,
    pmAwayClub
  );
  wasmWriteInputText(JSON.stringify(offlineSnap));
  if (wasm.sim_init_from_snapshot_json()) {
    setupLiveMatchHud(offlineSnap, `EXHIBITION · ${offlineSnap.format.name}`);
  }
}

async function submitOfficialSessionResult() {
  if (!wasm || !activeOfficialSession || activeOfficialSession.submitting || activeOfficialSession.completed) {
    return;
  }
  wasm.sim_export_summary_json();
  let summary = JSON.parse(wasmReadText());
  if (!summary.finished) {
    wasm.sim_auto_step(90000);
    wasm.sim_export_summary_json();
    summary = JSON.parse(wasmReadText());
  }
  lastShootoutScore = summary.shootout_score || null;

  const btn = document.getElementById("btn-submit-session");
  const session = activeOfficialSession;
  session.submitting = true;
  btn.disabled = true;
  btn.textContent = "Saving result…";
  const verifyBanner = document.getElementById("verify-banner");
  verifyBanner.hidden = true;
  try {
    if (!session.entry) {
      wasm.sim_export_input_log_json();
      const { frames_hex, claimed_final_hash_hex, claimed_score, hash_checkpoints } = JSON.parse(wasmReadText());
      session.entry = {
        id: session.sessionId + ":" + claimed_final_hash_hex,
        sessionId: session.sessionId, fixtureId: session.fixtureId, world: session.world,
        hash: claimed_final_hash_hex,
        body: JSON.stringify({
          actor_id: session.actorId || "part-alex",
          frames_hex, claimed_final_hash_hex, claimed_score, hash_checkpoints,
        }),
      };
    }
    const accepted = await submitResult(session.entry);
    session.completed = !!accepted;
    session.entry = null;
    if (session !== activeOfficialSession) {
      if (activeWorldId === session.world && ["season", "menu"].includes(currentScreen)) {
        await refreshWorldOverview().catch(() => {});
      }
      return;
    }
    btn.hidden = true;
    verifyBanner.hidden = false;
    verifyBanner.textContent = accepted ? "Result saved" : "Result not saved. Check the fixture in your season.";
  } catch {
    if (session !== activeOfficialSession) return;
    verifyBanner.hidden = false;
    verifyBanner.textContent = "Save pending. Keep this tab open until the result is confirmed.";
  } finally {
    session.submitting = false;
    if (session === activeOfficialSession) {
      btn.disabled = false;
      btn.textContent = "Retry save";
    }
  }
}

async function recoverOfficialResults() {
  const world = activeWorldId;
  const active = () => world === activeWorldId && ["season", "menu"].includes(currentScreen);
  if (!active()) return;
  const changed = await retryResults(world, active);
  if (changed && active()) {
    await refreshWorldOverview().catch(() => {});
  }
}

window.addEventListener("online", () => {
  if (currentScreen === "match" && fulltimeShown && activeOfficialSession?.entry) {
    submitOfficialSessionResult();
  } else {
    recoverOfficialResults();
  }
});

// --- Pre-Match Screen Renderer ---

function computeClubRatings(roster) {
  if (!roster || !roster.squad) return { att: 82, mid: 82, def: 81 };
  const byRole = (r) => roster.squad.filter((p) => p.role === r).map((p) => p.overall);
  const avg = (arr, fb) => (arr.length ? Math.round(arr.reduce((a, b) => a + b, 0) / arr.length) : fb);
  return {
    att: avg(byRole("Forward"), 83),
    mid: avg(byRole("Midfielder"), 83),
    def: avg([...byRole("Defender"), ...byRole("Goalkeeper")], 82),
  };
}

function renderPreMatchTeamCard(prefix, clubId, kitColorHex, kitTextColorHex) {
  const r = getClubRosterWithFallback(clubId);
  if (!r) return;

  const crest = document.getElementById(`pm-${prefix}-crest`);
  renderClubCrest(crest, clubId, r.short_name);
  crest.style.setProperty("--kit-color", kitColorHex || r.primary_color);
  crest.style.color = kitTextColorHex || "#ffffff";

  document.getElementById(`pm-${prefix}-name`).textContent = r.name;
  document.getElementById(`pm-${prefix}-stadium`).textContent = r.stadium;

  const fmtName = FORMAT_OPTIONS[pmFmtIdx].id;
  document.getElementById(`pm-${prefix}-fmt`).textContent =
    fmtName === "11v11" ? r.formation_11v11 : r.formation_5v5;

  const rat = computeClubRatings(r);
  document.getElementById(`pm-${prefix}-ratings`).innerHTML = `
    <div class="pm-rat-box"><div class="pm-rat-num">${rat.att}</div><div class="pm-rat-lbl">ATT</div></div>
    <div class="pm-rat-box"><div class="pm-rat-num">${rat.mid}</div><div class="pm-rat-lbl">MID</div></div>
    <div class="pm-rat-box"><div class="pm-rat-num">${rat.def}</div><div class="pm-rat-lbl">DEF</div></div>
  `;

  const starters = fmtName === "11v11" ? r.squad : r.squad.filter((p) => p.selected_5v5);
  const ul = document.getElementById(`pm-${prefix}-starters`);
  ul.innerHTML = starters
    .map(
      (p) => `
      <li>
        <span><strong>#${p.shirt_number}</strong> ${p.name}</span>
        <span class="ovr-pill">${p.overall}</span>
      </li>`
    )
    .join("");
}

function renderPreMatchScreen() {
  const locked = Boolean(pendingOfficialFixture);

  if (locked) {
    pmHomeClub = pendingOfficialFixture.homeClubId;
    pmAwayClub = pendingOfficialFixture.awayClubId;
    pmSideIdx = normalizeOfficialSideIdx(pendingOfficialFixture, pmSideIdx);
  } else {
    const availableClubs = getAvailableClubOrder();
    if (!availableClubs.includes(pmHomeClub)) {
      pmHomeClub = availableClubs[0] || "man-utd";
    }
    if (!availableClubs.includes(pmAwayClub) || pmAwayClub === pmHomeClub) {
      pmAwayClub = availableClubs.find((c) => c !== pmHomeClub) || pmHomeClub;
    }
  }

  document.getElementById("pm-home-prev").disabled = locked;
  document.getElementById("pm-home-next").disabled = locked;
  document.getElementById("pm-away-prev").disabled = locked;
  document.getElementById("pm-away-next").disabled = locked;

  document.getElementById("pm-context-banner").textContent = locked
    ? `OFFICIAL · ${pendingOfficialFixture.stageLabel}`
    : "EXHIBITION MATCH";

  const hRoster = getClubRosterWithFallback(pmHomeClub);
  const aRoster = getClubRosterWithFallback(pmAwayClub);
  const kits = resolveMatchKits(
    pmHomeClub,
    pmAwayClub,
    hRoster && hRoster.primary_color,
    aRoster && aRoster.primary_color
  );

  const isAwayClash = aRoster && kits.awayOutfield.shirt.toLowerCase() !== aRoster.primary_color.toLowerCase();
  document.getElementById("pm-away-kit-tag").textContent = isAwayClash ? "CLASH AWAY KIT" : "HOME KIT";

  renderPreMatchTeamCard("home", pmHomeClub, kits.homeOutfield.shirt, kits.homeOutfield.numberColor);
  renderPreMatchTeamCard("away", pmAwayClub, kits.awayOutfield.shirt, kits.awayOutfield.numberColor);

  document.getElementById("pm-side-val").textContent = SIDE_MODES[pmSideIdx].label;
  document.getElementById("pm-fmt-val").textContent = FORMAT_OPTIONS[pmFmtIdx].label;
  document.getElementById("pm-dur-val").textContent = DURATION_OPTIONS[pmDurIdx].label;
  document.getElementById("pm-diff-val").textContent = DIFF_OPTIONS[pmDiffIdx].label;
  document.getElementById("pm-cam-val").textContent = CAMERA_LABELS[engine3d.cameraMode];
  syncWeatherLabels();
  syncControlSettingsUi();

  engine3d.updatePreMatchShowcase(hRoster, aRoster);
}

// --- Match HUD, Control Settings UI, Weather, Auto-Switch, Live Substitutions, Radar, Pause & Replay ---

function showGoalBroadcastBanner(title, sub, ticks = 150) {
  document.getElementById("goal-banner-title").textContent = title;
  document.getElementById("goal-banner-sub").textContent = sub;
  document.getElementById("goal-banner").hidden = false;
  goalBannerTicks = ticks;
}

function startActionRebind(context, actionKey, label) {
  rebindState = { context, actionKey, label, waitingRelease: true };
  const banner = document.getElementById("rebind-capture-banner");
  const promptEl = document.getElementById("rebind-capture-prompt");
  if (banner) banner.hidden = false;
  if (promptEl) {
    promptEl.textContent = `REBIND [${context.toUpperCase()}] ${label} — Press any controller button (or click again to cycle)`;
  }
  renderControlBindingLists();
  GameAudio.uiTick(560);
}

function renderControlBindingLists() {
  const attUl = document.getElementById("ctrl-attack-bindings-list");
  const defUl = document.getElementById("ctrl-defense-bindings-list");
  if (!attUl || !defUl) return;
  const style = detectConnectedPromptStyle();

  const buildList = (ul, context, metaList, stickRows) => {
    ul.innerHTML = "";
    for (const [lbl, stickAction] of stickRows) {
      const li = document.createElement("li");
      const glyph = `${glyphFor(controlProfile, stickAction, context, style)} / ${glyphFor(controlProfile, stickAction, context, "keyboard")}`;
      li.innerHTML = `<span>${lbl}</span><span class="rebind-pill static-pill">${glyph}</span>`;
      ul.appendChild(li);
    }
    for (const item of metaList) {
      const boundPhys = controlProfile[context][item.key];
      const isListening = Boolean(
        rebindState && rebindState.context === context && rebindState.actionKey === item.key
      );
      const glyph = boundPhys ? glyphFor(controlProfile, item.key, context, style) : "UNBOUND";
      const kbLabel = boundPhys ? glyphFor(controlProfile, item.key, context, "keyboard") : "—";
      const sharedWith = boundPhys
        ? metaList.filter((m) => m.key !== item.key && controlProfile[context][m.key] === boundPhys).map((m) => m.short)
        : [];
      const li = document.createElement("li");
      const labelSpan = document.createElement("span");
      labelSpan.textContent = item.label;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `rebind-pill${isListening ? " listening" : ""}`;
      btn.title =
        `Keyboard: ${kbLabel}` +
        (sharedWith.length ? ` · Shared with ${sharedWith.join(", ")} (context-resolved)` : "") +
        " · Click to rebind with controller or click again to cycle (last option = unbound)";
      btn.textContent = isListening ? "PRESS BUTTON..." : `${glyph} · ${kbLabel}`;
      btn.addEventListener("click", () => {
        if (isListening) {
          // Clicking while listening cycles through canonical physical inputs (then "unbound") with collision auto-swap!
          const cycle = [...PHYSICAL_BINDABLE_INPUTS, null];
          const curIdx = cycle.indexOf(boundPhys ?? null);
          const nextPhys = cycle[(curIdx + 1) % cycle.length];
          rebindControlProfileAction(context, item.key, nextPhys);
          rebindState = null;
          const banner = document.getElementById("rebind-capture-banner");
          if (banner) banner.hidden = true;
          syncControlSettingsUi();
          GameAudio.uiConfirm();
        } else {
          startActionRebind(context, item.key, item.label);
        }
      });
      li.appendChild(labelSpan);
      li.appendChild(btn);
      ul.appendChild(li);
    }
  };

  buildList(attUl, "attack", ATTACK_ACTION_META, [
    ["360° Dribble & Aim", "dribble"],
    ["Skill Moves / Knock-On", "skillMove"],
  ]);
  buildList(defUl, "defense", DEFENSE_ACTION_META, [
    ["Player Movement", "move"],
    ["Manual Player Switch (Dir)", "manualSwitch"],
  ]);

  const defBadge = document.getElementById("ctrl-def-mode-badge");
  if (defBadge) {
    defBadge.textContent =
      controlProfile.defendingMode === "legacy"
        ? "LEGACY (AUTO-TACKLE)"
        : "TACTICAL (FIFA 12)";
  }
}

function syncControlSettingsUi() {
  autoSwitchIdx = autoSwitchCodeFromName(controlProfile.autoSwitch);
  syncAutoSwitchLabels();

  // Keep every settings dropdown on Screen 5 AND Pause Modal synced to controlProfile
  document.querySelectorAll("select[data-cset]").forEach((sel) => {
    const key = sel.getAttribute("data-cset");
    if (!key) return;
    if (key === "fastCharge") {
      sel.value = fastCharge ? "fast" : "normal";
    } else if (key === "analogSprint") {
      sel.value = controlProfile.analogSprint ? "on" : "off";
    } else if (controlProfile[key] !== undefined) {
      sel.value = String(controlProfile[key]);
    }
  });

  // Update Pre-Match quick steppers
  const pmPreset = document.getElementById("pm-preset-val");
  if (pmPreset) {
    const presetMeta = CONTROL_PRESETS[controlProfile.preset];
    pmPreset.textContent = presetMeta ? presetMeta.label : "CUSTOM";
  }
  // Preset description / tooltip (Screen 5 + Pause drawer)
  const presetMeta = CONTROL_PRESETS[controlProfile.preset];
  const presetDesc = presetMeta
    ? presetMeta.description
    : "Custom: your own remapped Attack / Defense bindings (exported with the profile JSON).";
  document.querySelectorAll("[data-cset-hint='preset']").forEach((el) => {
    el.textContent = presetDesc;
  });
  document.querySelectorAll("select[data-cset='preset']").forEach((el) => {
    el.title = presetDesc;
  });
  const pmDef = document.getElementById("pm-def-val");
  if (pmDef) {
    pmDef.textContent = controlProfile.defendingMode === "legacy" ? "LEGACY" : "TACTICAL";
  }

  renderControlBindingLists();
}

function applyControlSettingChange(key, value) {
  if (key === "fastCharge") {
    setFastCharge(value === "fast");
    syncControlSettingsUi();
    GameAudio.uiTick(580);
    return;
  }
  if (key === "preset") {
    // Applies bindings (and Two-Button's bundled Assisted/Legacy settings) — see control_profile.js
    applyPresetToProfile(controlProfile, value);
  } else if (key === "analogSprint") {
    controlProfile.analogSprint = value === "on" || value === true;
  } else if (key === "autoSwitch") {
    controlProfile.autoSwitch = ["auto", "air_balls", "manual"].includes(value) ? value : "air_balls";
  } else if (key === "autoSwitchMoveAssist") {
    controlProfile.autoSwitchMoveAssist = ["none", "low", "high"].includes(value) ? value : "none";
  } else if (key === "defendingMode") {
    controlProfile.defendingMode = value === "legacy" ? "legacy" : "tactical";
  } else if (["passAssist", "throughAssist", "shotAssist", "crossAssist"].includes(key)) {
    controlProfile[key] = ["assisted", "semi", "manual"].includes(value) ? value : "assisted";
  }
  saveControlProfile();
  enqueueControlSettingsSync();
  syncControlSettingsUi();
  GameAudio.uiTick(580);
}

function stepControlPreset(dir = 1) {
  const order = ["classic", "alternate", "two_button"];
  const idx = order.indexOf(controlProfile.preset);
  const next = order[((idx < 0 ? 0 : idx) + dir + order.length) % order.length];
  applyControlSettingChange("preset", next);
}

function toggleDefendingMode() {
  applyControlSettingChange(
    "defendingMode",
    controlProfile.defendingMode === "tactical" ? "legacy" : "tactical"
  );
}

function syncAutoSwitchLabels() {
  const opt = AUTO_SWITCH_OPTIONS[autoSwitchIdx] || AUTO_SWITCH_OPTIONS[0];
  const pmEl = document.getElementById("pm-sw-val");
  if (pmEl) pmEl.textContent = opt.label;
  const hudEl = document.getElementById("btn-hud-sw");
  if (hudEl) hudEl.textContent = `SW: ${opt.short}`;
  const pauseEl = document.getElementById("btn-pause-sw");
  if (pauseEl) pauseEl.textContent = `AUTO-SWITCH: ${opt.label}`;
}

function stepAutoSwitch(dir = 1) {
  const nextIdx = (autoSwitchIdx + dir + AUTO_SWITCH_OPTIONS.length) % AUTO_SWITCH_OPTIONS.length;
  const opt = AUTO_SWITCH_OPTIONS[nextIdx] || AUTO_SWITCH_OPTIONS[0];
  applyControlSettingChange("autoSwitch", opt.name);
}

function syncWeatherLabels() {
  const mode = engine3d.weatherMode || "night";
  const full = WEATHER_LABELS[mode] || "FLOODLIT NIGHT";
  const pmEl = document.getElementById("pm-wx-val");
  if (pmEl) pmEl.textContent = full;
  const hudEl = document.getElementById("btn-hud-wx");
  if (hudEl) hudEl.textContent = `WX: ${mode.toUpperCase()}`;
  const pauseEl = document.getElementById("btn-pause-wx");
  if (pauseEl) pauseEl.textContent = `WEATHER: ${full}`;
}

function cycleMatchWeather() {
  engine3d.cycleWeatherPreset();
  syncWeatherLabels();
  GameAudio.uiTick(580);
}

function cycleMatchCamera(direction = 1) {
  const mode = engine3d.cycleCameraPreset(direction === -1 ? -1 : 1);
  const label = CAMERA_LABELS[mode];
  document.getElementById("btn-hud-cam").textContent = `CAM: ${mode.toUpperCase()}`;
  document.getElementById("btn-pause-cam").textContent = `CAMERA ANGLE: ${label}`;
  GameAudio.uiTick(600);
}

function togglePauseModal() {
  resetMatchKeys();
  padEdges.length = 0;
  paused = !paused;
  if (!paused) resumeClock();
  const modal = document.getElementById("pause-modal");
  modal.hidden = !paused;
  if (paused && currentSnapshot) {
    document.getElementById("pause-scoreline").textContent =
      `${currentSnapshot.home.short_name} ${document.getElementById("sb-score").textContent} ${currentSnapshot.away.short_name}`;
    if (!document.getElementById("pause-subs-panel").hidden) {
      renderPauseSubsPanel();
    }
    syncControlSettingsUi();
  }
  GameAudio.uiTick(paused ? 420 : 620);
}

function togglePauseSubsDrawer(forceOpen = null) {
  const panel = document.getElementById("pause-subs-panel");
  const ctrlPanel = document.getElementById("pause-ctrl-panel");
  const card = document.getElementById("pause-modal-card");
  const nextOpen = forceOpen !== null ? forceOpen : panel.hidden;
  if (nextOpen && ctrlPanel) {
    ctrlPanel.hidden = true;
    card.classList.remove("ctrl-open");
  }
  panel.hidden = !nextOpen;
  card.classList.toggle("subs-open", nextOpen);
  if (nextOpen) {
    subsArmedSlot = null;
    renderPauseSubsPanel();
  }
  GameAudio.uiTick(540);
}

function togglePauseCtrlDrawer(forceOpen = null) {
  const ctrlPanel = document.getElementById("pause-ctrl-panel");
  const subsPanel = document.getElementById("pause-subs-panel");
  const card = document.getElementById("pause-modal-card");
  if (!ctrlPanel) return;
  const nextOpen = forceOpen !== null ? forceOpen : ctrlPanel.hidden;
  if (nextOpen && subsPanel) {
    subsPanel.hidden = true;
    card.classList.remove("subs-open");
  }
  ctrlPanel.hidden = !nextOpen;
  card.classList.toggle("ctrl-open", nextOpen);
  if (nextOpen) {
    syncControlSettingsUi();
  }
  GameAudio.uiTick(560);
}

function renderPauseSubsPanel() {
  if (!currentSnapshot) return;
  if (wasm && wasm.sim_export_teams_json && wasm.sim_export_teams_json() > 2) {
    try {
      const liveTeams = JSON.parse(wasmReadText());
      if (liveTeams.home && liveTeams.away) {
        currentSnapshot.home = liveTeams.home;
        currentSnapshot.away = liveTeams.away;
        if (Array.isArray(liveTeams.subs_used)) subsUsedCount = liveTeams.subs_used;
      }
    } catch (_e) {
      // Keep snapshot teams
    }
  }

  const homeBtn = document.getElementById("btn-subs-home");
  const awayBtn = document.getElementById("btn-subs-away");
  homeBtn.textContent = currentSnapshot.home.short_name || "HOME";
  awayBtn.textContent = currentSnapshot.away.short_name || "AWAY";
  homeBtn.classList.toggle("active", subsSide === 0);
  awayBtn.classList.toggle("active", subsSide === 1);

  const used = subsUsedCount[subsSide] || 0;
  // Match the team limit enforced by Sim::apply_substitution.
  const rem = Math.max(0, 5 - used);
  document.getElementById("subs-remaining-pill").textContent = `${rem} ${rem === 1 ? "substitution" : "substitutions"} left`;

  const team = subsSide === 0 ? currentSnapshot.home : currentSnapshot.away;
  const starters = team.starters || [];
  const bench = team.substitutes || team.bench || [];
  const packed = currSimPacked || readPackedState();
  const pps = packed ? packed[6] : starters.length;

  const hintEl = document.getElementById("subs-status-hint");
  if (!bench.length) {
    hintEl.textContent = "All 11 official squad members are already on the pitch in 11v11 mode.";
  } else if (rem <= 0) {
    hintEl.textContent = `${team.short_name} has no substitutions left.`;
  } else if (subsArmedSlot !== null && starters[subsArmedSlot]) {
    const outM = starters[subsArmedSlot];
    const reqRole = subsArmedSlot === 0 ? "Goalkeeper" : "Outfielder";
    hintEl.textContent = `Subbing OFF #${outM.shirt_number} ${outM.name} — click a ${reqRole} on the bench to bring ON!`;
  } else {
    hintEl.textContent = "Click any active player on the pitch, then click a 100% fresh bench reserve to swap.";
  }

  const sList = document.getElementById("subs-starters-list");
  sList.innerHTML = "";
  starters.slice(0, pps).forEach((m, slotIdx) => {
    let stamPct = 100;
    let sentOff = false;
    let hasYellow = false;
    if (packed && packed.length >= 18 + (subsSide * pps + slotIdx + 1) * 10) {
      const flags = packed[18 + (subsSide * pps + slotIdx) * 10 + 9] >>> 0;
      stamPct = Math.round(((flags >>> 4) & 0x7ff) / 10);
      sentOff = ((flags >>> 26) & 1) === 1;
      hasYellow = ((flags >>> 27) & 1) === 1;
    }
    const rb = roleBadgeMeta(m.role);
    const stamCol = stamPct < 35 ? "#ef4444" : stamPct < 60 ? "#facc15" : "#22c55e";
    const cardBadge = sentOff
      ? `<span class="fph-card card-red" title="Sent Off"></span>`
      : hasYellow
        ? `<span class="fph-card" title="Yellow Card"></span>`
        : "";
    const disabled = sentOff || rem <= 0 || !bench.length;

    const row = document.createElement("div");
    row.className = `subs-row${subsArmedSlot === slotIdx ? " armed" : ""}${disabled ? " disabled" : ""}`;
    row.innerHTML = `
      <div class="subs-row-left">
        <strong>#${m.shirt_number}</strong>
        <span class="role-tag ${rb.cls}">${rb.label}</span>
        <span class="subs-row-name">${m.name}</span>
        ${cardBadge}
      </div>
      <div class="subs-row-right">
        <span>${stamPct}%</span>
        <span class="subs-stam-mini"><span style="width:${stamPct}%;background:${stamCol}"></span></span>
      </div>
    `;
    if (!disabled) {
      row.addEventListener("click", () => {
        subsArmedSlot = subsArmedSlot === slotIdx ? null : slotIdx;
        GameAudio.uiTick(520);
        renderPauseSubsPanel();
      });
    }
    sList.appendChild(row);
  });

  const bList = document.getElementById("subs-bench-list");
  bList.innerHTML = "";
  if (!bench.length) {
    bList.innerHTML = `<div class="subs-row disabled"><span>No unused reserves in 11v11</span></div>`;
    return;
  }

  bench.forEach((m, benchIdx) => {
    const rb = roleBadgeMeta(m.role);
    const isGk = m.role === "Goalkeeper";
    const a = m.attributes || {};
    const ovr =
      m.overall ||
      (isGk
        ? Math.round(((a.goalkeeping || 84) * 2 + (a.positioning || 82) + (a.passing || 76)) / 4)
        : Math.round(
            ((a.pace || 82) +
              (a.shooting || 80) +
              (a.passing || 82) +
              (a.dribbling || 82) +
              (a.tackling || 75) +
              (a.positioning || 82)) /
              6
          ));
    const roleMismatch =
      subsArmedSlot !== null && ((subsArmedSlot === 0 && !isGk) || (subsArmedSlot > 0 && isGk));
    const disabled = rem <= 0 || roleMismatch;

    const row = document.createElement("div");
    row.className = `subs-row${disabled ? " disabled" : ""}`;
    row.innerHTML = `
      <div class="subs-row-left">
        <strong>#${m.shirt_number}</strong>
        <span class="role-tag ${rb.cls}">${rb.label}</span>
        <span class="subs-row-name">${m.name}</span>
      </div>
      <div class="subs-row-right">
        <span class="ovr-pill">${ovr}</span>
        <span style="color:#4ade80;font-weight:800">100%</span>
      </div>
    `;
    if (!disabled) {
      row.addEventListener("click", () => {
        let targetSlot = subsArmedSlot;
        if (targetSlot === null) {
          // Auto-pick the most fatigued legal starter if user clicked bench directly!
          if (isGk) {
            targetSlot = 0;
          } else {
            let minStam = 9999;
            targetSlot = 1;
            for (let k = 1; k < pps; k++) {
              const fl = packed ? packed[18 + (subsSide * pps + k) * 10 + 9] >>> 0 : 1000 << 4;
              if (((fl >>> 26) & 1) === 1) continue;
              const st = (fl >>> 4) & 0x7ff;
              if (st < minStam) {
                minStam = st;
                targetSlot = k;
              }
            }
          }
        }
        engine3d.prepareSubstitute(subsSide, targetSlot, m, team);
        queuedReservedQueue[subsSide].push(
          0x8000 | ((targetSlot & 0x1f) << 5) | (benchIdx & 0x1f)
        );
        subsArmedSlot = null;
        GameAudio.uiConfirm();
        togglePauseModal(); // Unpauses immediately so next 60Hz tick applies the substitution!
      });
    }
    bList.appendChild(row);
  });
}

function toggleInstantReplay() {
  if (replayCount < 2) return;
  if (replayActive) {
    exitInstantReplay();
    return;
  }
  resetMatchKeys();
  padEdges.length = 0;
  paused = true;
  document.getElementById("pause-modal").hidden = true;
  replayActive = true;
  document.getElementById("hud-prompt-strip").hidden = true;
  replaySeek = false;
  replayCursor = Math.max(0, replayCount - 180);
  const bar = document.getElementById("replay-bar");
  const scrub = document.getElementById("replay-scrub");
  scrub.max = String(Math.max(1, replayCount - 1));
  scrub.value = String(Math.floor(replayCursor));
  bar.hidden = false;
  document.getElementById("radar-wrap").hidden = true;
  GameAudio.uiConfirm();
}

function resumeClock() {
  // The first live frame must never catch up time spent in pause UI.
  lastLoopMs = engine3d.lastTime = performance.now();
}

function exitInstantReplay() {
  resumeClock();
  replayActive = false;
  paused = false;
  document.getElementById("replay-bar").hidden = true;
  document.getElementById("radar-wrap").hidden = false;
  GameAudio.uiTick(500);
}

function openFullTimeSummaryModal() {
  if (fulltimeShown || !wasm || !currentSnapshot) return;
  fulltimeShown = true;
  wasm.sim_export_summary_json();
  const summary = JSON.parse(wasmReadText());
  lastShootoutScore = summary.shootout_score || null;

  const penStr = lastShootoutScore ? ` (${lastShootoutScore[0]}-${lastShootoutScore[1]}P)` : "";
  document.getElementById("ft-home-name").textContent = currentSnapshot.home.short_name;
  document.getElementById("ft-away-name").textContent = currentSnapshot.away.short_name;
  document.getElementById("ft-score").textContent = `${summary.score[0]} - ${summary.score[1]}${penStr}`;

  const hPct = Math.round((homePossTicks / (homePossTicks + awayPossTicks)) * 100);
  const sumStat = (arr, field) => (arr || []).reduce((acc, s) => acc + (s[field] || 0), 0);
  const hShots = sumStat(summary.home_player_stats, "shots");
  const aShots = sumStat(summary.away_player_stats, "shots");
  const hSaves = sumStat(summary.home_player_stats, "saves");
  const aSaves = sumStat(summary.away_player_stats, "saves");

  document.getElementById("ft-stats-grid").innerHTML = `
    <div class="ft-stat-box"><div class="ft-stat-val">${hPct}% - ${100 - hPct}%</div><div class="ft-stat-lbl">Possession</div></div>
    <div class="ft-stat-box"><div class="ft-stat-val">${hShots} - ${aShots}</div><div class="ft-stat-lbl">Total Shots</div></div>
    <div class="ft-stat-box"><div class="ft-stat-val">${hSaves} - ${aSaves}</div><div class="ft-stat-lbl">GK Saves</div></div>
  `;

  const evUl = document.getElementById("ft-events-list");
  evUl.innerHTML = matchEventsLog.length
    ? matchEventsLog.slice(0, 8).map((e) => `<li><strong>${e.minute}'</strong> ${e.detail}</li>`).join("")
    : "<li>Clean tactical contest — no goals recorded in regulation.</li>";

  const submitBtn = document.getElementById("btn-submit-session");
  document.getElementById("btn-ft-rematch").hidden = !!activeOfficialSession;
  submitBtn.textContent = "Save result";
  submitBtn.hidden = !(activeOfficialSession && !activeOfficialSession.completed);
  document.getElementById("fulltime-modal").hidden = false;

  if (activeOfficialSession && !activeOfficialSession.completed) {
    submitOfficialSessionResult();
  }
}

function drainLiveMatchEvents(packed) {
  const len = wasm.sim_drain_events_json();
  if (len <= 2) return;
  const events = JSON.parse(wasmReadText());
  if (isAttractMatch) return;

  const halfLmm = currentSnapshot ? currentSnapshot.format.pitch_length_mm * 0.5 : 21000;
  const pan = packed ? Math.max(-0.78, Math.min(0.78, packed[9] / Math.max(1000, halfLmm))) : 0;

  for (const ev of events) {
    const kind = String(ev.event_type || "").toLowerCase();
    matchEventsLog.unshift(ev);

    if (kind === "goal" || kind === "shootout_goal") {
      GameAudio.playGoalCrowdRoar(pan);
      const impZ = packed ? packed[10] / 1000 : 0;
      const impY = packed ? packed[11] / 1000 : 1.25;
      engine3d.triggerGoalEffect(packed ? packed[15] : -1, impZ, impY);
      showGoalBroadcastBanner(kind === "shootout_goal" ? "PENALTY SCORED!" : "GOAL!", `${ev.minute}' · ${ev.detail}`, 175);
    } else if (kind === "woodwork") {
      GameAudio.playWoodworkClang(pan);
      showGoalBroadcastBanner("OFF THE WOODWORK!", `${ev.minute}' · ${ev.detail}`, 75);
    } else if (kind === "yellow_card") {
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("YELLOW CARD", `${ev.minute}' · ${ev.detail}`, 115);
    } else if (kind === "red_card") {
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("RED CARD — SENT OFF!", `${ev.minute}' · ${ev.detail}`, 140);
    } else if (kind === "blue_card") {
      // EA FC Rush 5-a-side: one minute in the sin bin.
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("BLUE CARD — SIN BIN", `${ev.minute}' · ${ev.detail}`, 130);
    } else if (kind === "keeper_eight_seconds") {
      // Law 12 (2025/26 on): keeper over 8 s with the ball in his hands -> corner kick.
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("8 SECONDS — CORNER KICK", `${ev.minute}' · ${ev.detail}`, 110);
    } else if (kind === "penalty_kick") {
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("PENALTY!", `${ev.minute}' · ${ev.detail}`, 110);
    } else if (kind === "advantage") {
      showGoalBroadcastBanner("ADVANTAGE", `${ev.minute}' · ${ev.detail}`, 60);
    } else if (kind === "sin_bin_end") {
      GameAudio.uiConfirm();
    } else if (kind === "substitution") {
      GameAudio.uiConfirm();
      if (wasm.sim_export_teams_json && wasm.sim_export_teams_json() > 2 && currentSnapshot) {
        try {
          const live = JSON.parse(wasmReadText());
          currentSnapshot.home = live.home;
          currentSnapshot.away = live.away;
          if (Array.isArray(live.subs_used)) subsUsedCount = live.subs_used;
          const subSide = ev.team === "Away" ? 1 : 0;
          const teamObj = subSide === 0 ? currentSnapshot.home : currentSnapshot.away;
          const subInId = ev.footballer_id || ev.player_id;
          const slotIdx = (teamObj.starters || []).findIndex((p) => p.footballer_id === subInId);
          if (slotIdx >= 0) {
            engine3d.replacePlayerActor(subSide, slotIdx, teamObj.starters[slotIdx], teamObj);
          }
        } catch (_e) {
          // Ignore JSON sync error
        }
      }
      showGoalBroadcastBanner("SUBSTITUTION", `${ev.minute}' · ${ev.detail}`, 130);
    } else if (kind === "shot") {
      GameAudio.playKick(0.95, pan);
    } else if (kind === "pass") {
      GameAudio.playKick(0.45, pan);
    } else if (kind === "save") {
      GameAudio.playSaveSlap(pan);
    } else if (kind === "extra_time_start") {
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("EXTRA TIME", ev.detail, 120);
    } else if (kind === "penalty_shootout_start") {
      GameAudio.playWhistle(true, pan);
      showGoalBroadcastBanner("PENALTY SHOOTOUT", ev.detail, 140);
    } else if (kind === "foul" || kind === "kick_off" || kind === "half_time") {
      GameAudio.playWhistle(false, pan);
    } else if (kind === "full_time") {
      GameAudio.playWhistle(true, 0);
      openFullTimeSummaryModal();
    }
  }
}

function setHudText(id, text) {
  const node = document.getElementById(id);
  if (node.textContent !== text) node.textContent = text;
}

const cornerCache = [{}, {}];
function updatePlayerCornerHuds(packed) {
  if (!currentSnapshot) return;
  const pps = packed[6];
  const homeCtrl = packed[7];
  const awayCtrl = packed[8];
  const cueBase = 18 + pps * 20 + 7;
  const hasCueWords = packed.length >= cueBase + pps * 2;

  const KICK_BADGE_LABELS = {
    1: "PASS",
    2: "THROUGH",
    3: "CROSS",
    4: "SHOT",
    5: "CHIP",
    6: "POWER",
    7: "LOFT",
  };

  const updateCorner = (side, ctrlIdx, prefix) => {
    const n = side * pps + ctrlIdx;
    if (n < 0 || n >= pps * 2) return;
    const b = 18 + n * 10;
    const shirt = packed[b + 2];
    const flags = packed[b + 9] >>> 0;
    const stamina = ((flags >>> 4) & 0x7ff) / 1000;
    const charge = ((flags >>> 15) & 0x7ff) / 1000;
    const sentOff = ((flags >>> 26) & 1) === 1;
    const hasYellow = ((flags >>> 27) & 1) === 1;
    const cueWord = hasCueWords ? packed[cueBase + n] >>> 0 : 0;
    const kickKind = cueWord & 0x7;
    const kickFinesse = ((cueWord >>> 3) & 1) === 1;

    const team = side === 0 ? currentSnapshot.home : currentSnapshot.away;
    const member = team.starters && team.starters[ctrlIdx];
    const cache = cornerCache[side];
    // Ignore facing, animation ticks and imperceptible stamina differences.
    // Only a changed percentage or badge needs a style or text update.
    const bars = Math.round(stamina * 100) * 128 + Math.round(charge * 100);
    const badge = (cueWord & 15) | (sentOff << 4) | (hasYellow << 5) | ((charge > 0.01) << 6)
      | ((stamina < 0.3) << 7) | ((stamina < 0.55) << 8);
    if (cache.member === member && cache.shirt === shirt && cache.bars === bars && cache.badge === badge) return;
    cache.member = member;
    cache.shirt = shirt;
    cache.bars = bars;
    cache.badge = badge;
    const surname = member && member.name ? member.name.trim().split(/\s+/).slice(-1)[0].toUpperCase() : `PLAYER ${shirt}`;

    setHudText(`hud-${prefix}-num`, String(shirt));
    setHudText(`hud-${prefix}-name`, surname);
    const cardEl = document.getElementById(`hud-${prefix}-card`);
    if (cardEl) {
      cardEl.hidden = !(sentOff || hasYellow);
      cardEl.classList.toggle("card-red", sentOff);
    }
    const stamEl = document.getElementById(`hud-${prefix}-stam`);
    stamEl.style.transform = `scaleX(${stamina})`;
    stamEl.style.background = stamina < 0.3 ? "#ef4444" : stamina < 0.55 ? "#facc15" : "#22c55e";
    document.getElementById(`hud-${prefix}-pow`).style.transform = `scaleX(${charge})`;

    const kickEl = document.getElementById(`hud-${prefix}-kick`);
    if (kickEl) {
      if (charge > 0.01 && kickKind > 0) {
        const isChip = kickKind === 5;
        const isFinesse = !isChip && kickFinesse && kickKind === 4;
        setHudText(kickEl.id, isFinesse ? "FINESSE" : KICK_BADGE_LABELS[kickKind] || "KICK");
        kickEl.classList.toggle("badge-finesse", isFinesse);
        kickEl.classList.toggle("badge-chip", isChip);
        kickEl.hidden = false;
      } else {
        kickEl.hidden = true;
      }
    }
  };

  updateCorner(0, homeCtrl, "home");
  updateCorner(1, awayCtrl, "away");
}

const radarBase = document.createElement("canvas");
let radarPitch;
function drawRadarBase(radarCtx, W, H, halfL, halfW) {
  // Alternating botanical mower stripes (`IMG_0350.webp`!)
  const stripes = 8;
  const sw = (W - 8) / stripes;
  for (let s = 0; s < stripes; s++) {
    radarCtx.fillStyle = s % 2 === 0 ? "rgba(32, 96, 36, 0.78)" : "rgba(42, 114, 45, 0.78)";
    radarCtx.fillRect(4 + s * sw, 4, sw + 0.5, H - 8);
  }

  radarCtx.strokeStyle = "rgba(248, 250, 252, 0.58)";
  radarCtx.lineWidth = 1.25;
  radarCtx.strokeRect(4, 4, W - 8, H - 8);
  radarCtx.beginPath();
  radarCtx.moveTo(W * 0.5, 4);
  radarCtx.lineTo(W * 0.5, H - 4);
  radarCtx.stroke();
  radarCtx.beginPath();
  radarCtx.arc(W * 0.5, H * 0.5, 14, 0, Math.PI * 2);
  radarCtx.stroke();

  // Penalty boxes on radar
  const boxW =
    ((currentSnapshot.format.penalty_box_depth_mm || 11500) / Math.max(1, halfL * 2000)) * (W - 8);
  const boxH =
    ((currentSnapshot.format.penalty_box_width_mm || 26000) / Math.max(1, halfW * 2000)) * (H - 8);
  radarCtx.strokeRect(4, (H - boxH) * 0.5, boxW, boxH);
  radarCtx.strokeRect(W - 4 - boxW, (H - boxH) * 0.5, boxW, boxH);

  const mapX = (wx) => 4 + ((wx + halfL) / (halfL * 2)) * (W - 8);

  if ((currentSnapshot.format.players_per_side || 5) <= 6) {
    radarCtx.save();
    radarCtx.strokeStyle = "rgba(248, 250, 252, 0.52)";
    radarCtx.lineWidth = 1.0;
    radarCtx.setLineDash([3, 3]);
    for (const offX of [-halfL / 3, halfL / 3]) {
      const rx = mapX(offX);
      radarCtx.beginPath();
      radarCtx.moveTo(rx, 4);
      radarCtx.lineTo(rx, H - 4);
      radarCtx.stroke();
    }
    radarCtx.restore();
  }
}

function drawPitchRadar(packed) {
  if (!currentSnapshot) return;
  const W = radarCanvas.width;
  const H = radarCanvas.height;
  const halfL = currentSnapshot.format.pitch_length_mm / 2000;
  const halfW = currentSnapshot.format.pitch_width_mm / 2000;

  // The markings and stripes only change on a new pitch or radar resize.
  if (radarPitch !== currentSnapshot.format || radarBase.width !== W || radarBase.height !== H) {
    radarPitch = currentSnapshot.format;
    radarBase.width = W;
    radarBase.height = H;
    drawRadarBase(radarBase.getContext("2d"), W, H, halfL, halfW);
  }
  radarCtx.clearRect(0, 0, W, H);
  radarCtx.drawImage(radarBase, 0, 0);
  const mapX = (wx) => 4 + ((wx + halfL) / (halfL * 2)) * (W - 8);
  const mapY = (wy) => 4 + ((wy + halfW) / (halfW * 2)) * (H - 8);


  const kits = engine3d.stadiumData ? engine3d.stadiumData.kits : null;
  const homeCol = kits ? kits.homeOutfield.shirt : "#ef4444";
  const awayCol = kits ? kits.awayOutfield.shirt : "#38bdf8";

  const pps = packed[6];
  const homeCtrl = packed[7];
  const awayCtrl = packed[8];

  for (let n = 0; n < pps * 2; n++) {
    const b = 18 + n * 10;
    const side = packed[b];
    const idx = packed[b + 1];
    const flags = packed[b + 9] >>> 0;
    const sentOff = ((flags >>> 26) & 1) === 1;
    if (sentOff) continue;
    const px = mapX(packed[b + 4] / 1000);
    const py = mapY(packed[b + 5] / 1000);

    const isCtrl = side === 0 ? idx === homeCtrl : idx === awayCtrl;
    if (isCtrl) {
      radarCtx.strokeStyle = "#facc15";
      radarCtx.lineWidth = 1.5;
      radarCtx.beginPath();
      radarCtx.arc(px, py, 5.4, 0, Math.PI * 2);
      radarCtx.stroke();
    }

    radarCtx.fillStyle = side === 0 ? homeCol : awayCol;
    radarCtx.beginPath();
    radarCtx.arc(px, py, 3.7, 0, Math.PI * 2);
    radarCtx.fill();
    radarCtx.strokeStyle = "rgba(9, 15, 28, 0.8)";
    radarCtx.lineWidth = 0.9;
    radarCtx.stroke();
  }

  const bx = mapX(packed[9] / 1000);
  const by = mapY(packed[10] / 1000);
  radarCtx.fillStyle = "#ffffff";
  radarCtx.beginPath();
  radarCtx.arc(bx, by, 3.4, 0, Math.PI * 2);
  radarCtx.fill();
  radarCtx.strokeStyle = "#090f1c";
  radarCtx.lineWidth = 1.1;
  radarCtx.stroke();
}

// --- Main 60 Hz Game & Render Loop ---

function formatHalfBadge(half, phase) {
  if (phase === 12) return "FT";
  if (half === 3) return "ET1";
  if (half === 4) return "ET2";
  return `${half}H`;
}

// The server stamps the page with the id of the build it is serving; script, style and engine
// URLs carry it, so a browser can never pair this page with files from an earlier release.
const BUILD_ID = (document.querySelector('meta[name="psfc-build"]') || {}).content || "";
const WASM_URL = BUILD_ID ? `/wasm/b/${BUILD_ID}/psfc_wasm.wasm` : "/wasm/psfc_wasm.wasm";

// Keep both the menu lifetime and the timeout connected until the body
// finishes. A fetch promise alone settles as soon as headers arrive.
async function fetchMenuJson(url, opts = {}, ms = 4000) {
  const { signal } = seasonReads;
  const ctl = new AbortController();
  const cancel = () => ctl.abort();
  signal.addEventListener("abort", cancel, { once: true });
  const timer = setTimeout(cancel, ms);
  try {
    const response = await fetch(url, { ...opts, signal: ctl.signal });
    if (!response.ok || ctl.signal.aborted) return null;
    const data = await response.json();
    return ctl.signal.aborted ? null : data;
  } finally {
    clearTimeout(timer);
    signal.removeEventListener("abort", cancel);
  }
}

let lastLoopMs = performance.now();
let simAccumMs = 0;
let deferredTicks = 0;
let previousFaceButtons = 0;
let prevSimPacked = null;
let currSimPacked = null;
const SIM_STEP_MS = 1000 / 60;

// The prev/curr interpolation pair is only reset on a half change or packed-layout change. Phase
// changes (open play <-> restarts) used to reset it too, which made every actor jump one full tick
// in a single frame; renderFrame already snaps real per-actor and ball teleports on its own.
function simInterpPairBroken(prev, curr) {
  return !prev || prev.length !== curr.length || prev[2] !== curr[2];
}

const KICK_BUTTONS = BTN_PASS | BTN_SHOOT | BTN_LOB | BTN_THROUGH;
const camBasisLatch = [
  { prevKey: "rail", prevBasis: null, latchedBasis: null, ticksLeft: 0, lastKickButtons: 0, refX: 0, refY: 0, lastX: 0, lastY: 0 },
  { prevKey: "rail", prevBasis: null, latchedBasis: null, ticksLeft: 0, lastKickButtons: 0, refX: 0, refY: 0, lastX: 0, lastY: 0 },
];

function projectStickAxes(sx, sy, basis) {
  if (!basis || (basis.rightX === 1 && basis.rightZ === 0 && basis.fwdX === 0 && basis.fwdZ === -1)) {
    return [sx, sy];
  }
  const wx = Math.max(-127, Math.min(127, Math.round(sx * basis.rightX - sy * basis.fwdX)));
  const wy = Math.max(-127, Math.min(127, Math.round(sx * basis.rightZ - sy * basis.fwdZ)));
  return [wx, wy];
}

function projectInputToCameraBasis(inObj, slotIdx, attacking) {
  if (!inObj || !engine3d || typeof engine3d.getInputBasis !== "function") return inObj;
  const liveBasis = engine3d.getInputBasis() || {
    rightX: 1,
    rightZ: 0,
    fwdX: 0,
    fwdZ: -1,
    basisKey: "rail",
  };
  const st = camBasisLatch[slotIdx] || camBasisLatch[0];
  const lMag = Math.hypot(inObj.mx || 0, inObj.my || 0);

  if (liveBasis.basisKey !== st.prevKey) {
    // Only a run already in progress should keep the old camera's
    // direction. Compare with the stick *before* the cut, so a fresh
    // pass or turn uses the angle the player can now see.
    const previous = Math.hypot(st.lastX, st.lastY);
    if (lMag > 32 && previous > 32 && st.prevBasis) {
      st.latchedBasis = st.prevBasis;
      st.ticksLeft = 18;
      st.refX = st.lastX / previous;
      st.refY = st.lastY / previous;
    } else {
      st.latchedBasis = null;
      st.ticksLeft = 0;
    }
    st.prevKey = liveBasis.basisKey;
  }

  // A fresh kick aims in the visible camera, even with the same stick
  // direction as the run. Shared defensive buttons and a charge already
  // underway must not turn that run. Two-button passes resolve later.
  const kicks = (inObj.btns | inObj.ctxPassMask) & KICK_BUTTONS;
  if (attacking && (kicks & ~st.lastKickButtons)) {
    st.latchedBasis = null;
    st.ticksLeft = 0;
  }
  st.lastKickButtons = kicks;

  let moveBasis = liveBasis;
  if (st.ticksLeft > 0 && st.latchedBasis) {
    if (lMag <= 24) {
      st.ticksLeft = 0;
      st.latchedBasis = null;
    } else {
      const cos = (inObj.mx / lMag) * st.refX + (inObj.my / lMag) * st.refY;
      if (cos < 0.88) {
        st.ticksLeft = 0;
        st.latchedBasis = null;
      } else {
        moveBasis = st.latchedBasis;
        st.ticksLeft--;
      }
    }
  }
  st.lastX = inObj.mx;
  st.lastY = inObj.my;
  st.prevBasis = liveBasis;

  if (moveBasis.basisKey === "rail" && liveBasis.basisKey === "rail") return inObj;
  const [mx, my] = projectStickAxes(inObj.mx || 0, inObj.my || 0, moveBasis);
  const [ax, ay] = projectStickAxes(inObj.ax || 0, inObj.ay || 0, liveBasis);
  return { ...inObj, mx, my, ax, ay };
}

// --- HUD button-prompt strip (attack prompts in possession, defense prompts out of possession) ---
const HUD_PROMPTS_STORAGE_KEY = "psfc_hud_prompts_v1";
let hudPromptsEnabled = (() => {
  try {
    return localStorage.getItem(HUD_PROMPTS_STORAGE_KEY) !== "off";
  } catch (_e) {
    return true;
  }
})();
let hudPromptCacheKey = "";

/** Mirrors the main-loop context resolution (authoritative sim hold-word bits, else ball owner). */
function sideAttackingFromPacked(packed, side) {
  if (!packed) return false;
  const ownerNow = packed[15];
  const effOwner = ownerNow === 0 || ownerNow === 1 ? ownerNow : lastKnownOwnerSide;
  const holdWordIdx = 18 + packed[6] * 20 + 6;
  const holdWord = packed.length > holdWordIdx ? packed[holdWordIdx] >>> 0 : 0;
  if ((holdWord & 0x04000000) !== 0) return (holdWord & (1 << (24 + side))) !== 0;
  return effOwner === side;
}

function setHudPromptsEnabled(on) {
  hudPromptsEnabled = Boolean(on);
  try {
    localStorage.setItem(HUD_PROMPTS_STORAGE_KEY, hudPromptsEnabled ? "on" : "off");
  } catch (_e) {}
  hudPromptCacheKey = "";
  const btn = document.getElementById("btn-hud-prompts");
  if (btn) {
    btn.textContent = hudPromptsEnabled ? "PROMPTS: ON" : "PROMPTS: OFF";
    btn.setAttribute("aria-pressed", hudPromptsEnabled ? "true" : "false");
  }
  const strip = document.getElementById("hud-prompt-strip");
  if (strip && !hudPromptsEnabled) strip.hidden = true;
}

function updateHudPromptStrip(packed) {
  const strip = document.getElementById("hud-prompt-strip");
  if (!strip) return;
  const sideMode = SIDE_MODES[pmSideIdx]?.id || "home_vs_cpu";
  if (!hudPromptsEnabled || sideMode === "cpu_vs_cpu" || replayActive) {
    strip.hidden = true;
    hudPromptCacheKey = "";
    return;
  }
  // Rebuild only on possession, device or binding changes. Avoid a map,
  // spread objects and a second array on every live frame.
  const first = sideMode === "away_vs_cpu" ? 1 : 0;
  const local = sideMode === "local_2p";
  const ctx = sideAttackingFromPacked(packed, first) ? "attack" : "defense";
  const family = promptFamilyForSlot(0);
  const otherCtx = local && sideAttackingFromPacked(packed, 1) ? "attack" : "defense";
  const otherFamily = local ? promptFamilyForSlot(1) : "";
  const corner = packed[3] === 3;
  const key = `${controlRevision}|${sideMode}|${corner}|${ctx}|${family}|${otherCtx}|${otherFamily}`;
  if (key === hudPromptCacheKey && !strip.hidden) return;
  hudPromptCacheKey = key;
  const resolved = [{ slot: 0, ctx, family }];
  if (local) resolved.push({ slot: 1, ctx: otherCtx, family: otherFamily });
  const rows = resolved.map(r => {
    const takingCorner = corner && r.ctx === "attack";
    const rowKey = `${local ? r.slot : "solo"}|${r.family}|${r.ctx}|${takingCorner}`;
    const cached = hudPromptRows.get(rowKey);
    if (cached) return cached;
    const row = document.createElement("div");
    row.className = `hud-prompt-row hud-prompt-${r.ctx}`;
    const tag = document.createElement("span");
    tag.className = "hud-prompt-tag";
    tag.textContent = `${local ? `P${r.slot + 1} ` : ""}${takingCorner ? "CORNER" : r.ctx === "attack" ? "ATTACK" : "DEFEND"}`;
    row.appendChild(tag);
    const bindings = controlProfile.attack;
    for (const e of buildPromptEntries(controlProfile, r.ctx, r.family)) {
      if (takingCorner) {
        if (e.phys === bindings.cross && e.phys === bindings.pass) e.label = "SHORT/CROSS (AUTO)";
        else if (e.phys === bindings.pass) e.label = "SHORT";
        else if (e.phys === bindings.throughBall) e.label = "LEAD PASS";
        else if (e.phys === bindings.cross) e.label = "CROSS";
        else if (e.phys === bindings.shoot) e.label = "WHIPPED CROSS";
        else continue;
      }
      const item = document.createElement("span");
      item.className = "hud-prompt-item";
      const g = document.createElement("kbd");
      g.textContent = e.glyph;
      const l = document.createElement("span");
      l.textContent = e.label;
      item.appendChild(g);
      item.appendChild(l);
      row.appendChild(item);
    }
    hudPromptRows.set(rowKey, row);
    return row;
  });
  strip.replaceChildren(...rows);
  strip.hidden = false;
}

/**
 * Resolves `ctxPassMask` (several pass-family actions sharing one physical input, i.e. the
 * Two-Button preset) into exactly one of BTN_PASS / BTN_THROUGH / BTN_LOB using the ball
 * position along this side's attacking direction and the WORLD-space left stick. The choice is
 * latched at the press edge so the sim's power charge sees one constant button. Only the emitted
 * InputFrame is recorded, so replays and rollback stay deterministic.
 */
function applyContextPassForSide(inObj, side, packed) {
  const latch = contextPassLatches[side];
  const mask = inObj && inObj.ctxPassMask ? inObj.ctxPassMask : 0;
  if (!mask) {
    latch.bit = 0;
    return inObj;
  }
  let ctx = {};
  if (packed && packed.length > 10 && currentSnapshot && currentSnapshot.format) {
    const halfL = Math.max(1, (currentSnapshot.format.pitch_length_mm || 42000) / 2);
    const halfW = Math.max(1, (currentSnapshot.format.pitch_width_mm || 25000) / 2);
    const half = packed[2];
    // psfc-sim TeamSide::attack_sign: Home +x / Away −x, flipped when `half` is even
    const attackSign = (side === 0 ? 1 : -1) * (half % 2 === 0 ? -1 : 1);
    const mx = (inObj.mx || 0) / 127;
    const my = (inObj.my || 0) / 127;
    ctx = {
      forward: (packed[9] * attackSign) / halfL,
      wide: Math.abs(packed[10]) / halfW,
      stickFwd: mx * attackSign,
      stickMag: Math.min(1, Math.hypot(mx, my)),
    };
  }
  const bit = applyContextPassLatch(latch, mask, ctx);
  return { ...inObj, btns: (inObj.btns | bit) & 0xffff };
}

function resetSimInterpState() {
  // Building a stadium or loading a snapshot is outside the new match.
  // Do not replay that wall time as a burst of catch-up ticks at kickoff.
  lastLoopMs = performance.now();
  simAccumMs = 0;
  deferredTicks = 0;
  previousFaceButtons = 0;
  for (const st of camBasisLatch) {
    st.lastKickButtons = 0;
    st.prevKey = "rail";
    st.prevBasis = null;
    st.lastX = st.lastY = 0;
    st.latchedBasis = null;
    st.ticksLeft = 0;
  }
  const p = readPackedState();
  if (p) {
    prepareReplayBuffer(p.length);
    currSimPacked = new Int32Array(p);
    prevSimPacked = new Int32Array(p);
  } else {
    currSimPacked = null;
    prevSimPacked = null;
  }
}

// Match time follows the wall clock down to 1 frame a second: a slow frame is followed by as many
// sim steps as it took (up to MAX_SIM_STEPS_PER_FRAME, within SIM_CATCHUP_BUDGET_MS of work). A gap of
// more than a second is the tab having been suspended, not a slow frame, and is not played back.
const MAX_SIM_STEPS_PER_FRAME = 60;
// Reserve time for drawing and the newest input in a 16.7 ms display frame.
const SIM_CATCHUP_BUDGET_MS = 6;
// A nominal 60 Hz Chrome clock advances by 16,666 us. Allow its drift
// plus a small scheduling wobble, keeping the full signed time debt.
// Sub-tick refreshes only need rounding tolerance (e.g. 8.3 + 8.3 ms).
const FRAME_ROUNDING_MS = 1;
const FRAME_JITTER_MS = 3;
const FRAME_GAP_IS_SUSPEND_MS = 1000;
let previousFrameStalled = false;
let longestGapMs = 0;
let lateFrames = 0;

function mainLoop(nowMs) {
  // One hardware sample per display frame, including multi-tick catch-up.
  // Resolve bindings and camera basis per tick as possession can change.
  framePads = getConnectedPads();
  framePhysical = [];
  try {
    runFrame(nowMs);
  } finally {
    framePads = framePhysical = null;
  }
  requestAnimationFrame(mainLoop);
}

function runFrame(nowMs) {
  const wasPaused = paused;
  const rawDelta = Math.max(0, nowMs - lastLoopMs);
  if (currentScreen === "match" && !paused && rawDelta > 25 && rawDelta <= FRAME_GAP_IS_SUSPEND_MS) {
    longestGapMs = Math.max(longestGapMs, rawDelta);
    lateFrames++;
  }
  const frameDelta = rawDelta > FRAME_GAP_IS_SUSPEND_MS ? SIM_STEP_MS : rawDelta;
  lastLoopMs = nowMs;
  // A single suspend must not lower quality. Repeated slow frames in a
  // visible tab still need to reach the adaptive renderer on very slow GPUs.
  const stalled = rawDelta > FRAME_GAP_IS_SUSPEND_MS;
  if (!stalled || (previousFrameStalled && !document.hidden)) {
    engine3d.noteFrameTime(Math.min(rawDelta, FRAME_GAP_IS_SUSPEND_MS), nowMs);
  }
  previousFrameStalled = stalled && !document.hidden;

  syncGamepadConnectionState();
  pollGamepadMenuActions(nowMs);
  updateControllerVisualizer();
  if (currentScreen !== "match" || paused || replayActive) padEdges.length = 0;

  if (wasm && currentSnapshot) {
    if (currentScreen === "match" && replayActive && replayCount > 0) {
      const idx0 = Math.min(replayCount - 1, Math.floor(replayCursor));
      const idx1 = Math.min(replayCount - 1, idx0 + 1);
      const rAlpha = Math.max(0, Math.min(1, replayCursor - idx0));
      const camMode = REPLAY_CAM_MODES[replayCamIdx];
      engine3d.renderFrame(
        replayFrame(idx1),
        {
          active: true,
          camMode,
          playbackRate: REPLAY_RATE,
          seek: replaySeek,
          orbitAngle: replayCursor * 0.025 + 0.65,
        },
        replayFrame(idx0),
        rAlpha, false, nowMs
      );
      replaySeek = false;
      replayCursor += (frameDelta / SIM_STEP_MS) * REPLAY_RATE;
      if (replayCursor >= replayCount) {
        replayCursor = 0;
      }
      document.getElementById("replay-scrub").value = String(Math.floor(replayCursor));
      return;
    }

    let steps = 0;
    const stepStartMs = performance.now();
    if (!paused) {
      // Gamepad resume is detected inside this frame, after measuring
      // frameDelta. The elapsed interval still belongs to the pause.
      simAccumMs += wasPaused ? 0 : frameDelta;
      // Feed missed time through interpolation. A whole extra tick every
      // refresh doubles movement at 60 Hz and never catches up at 30 Hz.
      // Freeze recovery through release so held kicks keep their power.
      if (stalled) deferredTicks = 0;
      if (deferredTicks && !wasPaused && !previousFaceButtons && !isAttractMatch && currentScreen === "match") {
        const recovered = Math.min(deferredTicks, frameDelta / (8 * SIM_STEP_MS), 0.25);
        simAccumMs += recovered * SIM_STEP_MS;
        deferredTicks -= recovered;
      }
      // Rounded frame timestamps (16.6, 16.7, 16.7 ms) can otherwise
      // produce 0, 1, 2 ticks. Borrow only near the expected boundary
      // and keep the signed remainder so real clock drift is paid back.
      // Two 8.3 ms frames can also leave one tick just short at 120 Hz.
      const expected = Math.max(1, Math.round(frameDelta / SIM_STEP_MS));
      const tolerance = frameDelta >= SIM_STEP_MS - FRAME_JITTER_MS ? FRAME_JITTER_MS : FRAME_ROUNDING_MS;
      const due = Math.abs(simAccumMs - expected * SIM_STEP_MS) <= tolerance
        ? expected : Math.floor(simAccumMs / SIM_STEP_MS);
      steps = Math.min(MAX_SIM_STEPS_PER_FRAME, Math.max(0, due));
      simAccumMs -= steps * SIM_STEP_MS;
      // Step cap hit: drop the unrecoverable backlog instead of letting it pin alpha at 1.0 and
      // force max-step frames until it drains (spiral of catch-up frames).
      if (simAccumMs >= SIM_STEP_MS) simAccumMs = SIM_STEP_MS * 0.999;
    }
    // Preserve the sign. A borrowed tick is slightly ahead of display time.
    // Clamping here makes the player and ball take a short step every time
    // a near-60 Hz display drifts across a simulation boundary.
    const interpAlpha = paused ? 1.0 : simAccumMs / SIM_STEP_MS;

    // Advance simulation ticks at deterministic 60.0 Hz wall-clock pace
    if (isAttractMatch) {
      for (let s = 0; s < steps; s++) {
        if (s > 0 && performance.now() - stepStartMs > SIM_CATCHUP_BUDGET_MS) break;
        if (currSimPacked) prevSimPacked = currSimPacked;
        wasm.sim_tick(0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        const sub = readPackedState();
        if (sub) {
          currSimPacked = new Int32Array(sub);
          if (simInterpPairBroken(prevSimPacked, currSimPacked)) {
            prevSimPacked = currSimPacked;
          }
          if (sub[17] > 0) wasm.sim_drain_events_json();
        }
      }
      const p = currSimPacked || readPackedState();
      if (p && p[3] === 12 && !attractRestartInFlight) {
        startAttractBackgroundMatch();
      }
      engine3d.renderFrame(p, null, prevSimPacked || p, interpAlpha, false, nowMs);
    } else {
      if (!paused && currentScreen === "match" && steps === 0) latchPadPresses(Infinity);
      if (!paused && currentScreen === "match" && steps > 0) {
        const sideMode = SIDE_MODES[pmSideIdx].id;
        const homeHuman = sideMode === "home_vs_cpu" || sideMode === "local_2p";
        const awayHuman = sideMode === "away_vs_cpu" || sideMode === "local_2p";
        const swBits = ((AUTO_SWITCH_OPTIONS[autoSwitchIdx]?.code ?? 0) & 0x3) << 12;
        const gameplayFlags = 0x0800 | (fastCharge ? 0x0080 : 0);

        for (let s = 0; s < steps; s++) {
          // If catch-up exhausts the budget, reserve the final step for
          // current input. Otherwise a tap can disappear before the next poll.
          if (s > 0 && s + 1 < steps && performance.now() - stepStartMs > SIM_CATCHUP_BUDGET_MS) {
            deferredTicks = Math.min(MAX_SIM_STEPS_PER_FRAME, deferredTicks + steps - s - 1);
            steps = s + 1;
          }
          if (currSimPacked) prevSimPacked = currSimPacked;
          // Reconstruct earlier tick boundaries from the signed remainder.
          // The final tick always accepts the newest available input, even
          // when its event was delivered after the rAF timestamp.
          const remaining = steps - s - 1;
          const deadline = remaining ? nowMs - simAccumMs - remaining * SIM_STEP_MS : Infinity;
          const ownerNow = currSimPacked ? currSimPacked[15] : -1;
          const effOwner = ownerNow === 0 || ownerNow === 1 ? ownerNow : lastKnownOwnerSide;
          const ppsNow = currSimPacked ? currSimPacked[6] : 0;
          const holdWordIdx = 18 + ppsNow * 20 + 6;
          const holdWord =
            currSimPacked && currSimPacked.length > holdWordIdx ? currSimPacked[holdWordIdx] >>> 0 : 0;
          const hasAuthoritativeCtx = (holdWord & 0x04000000) !== 0;
          const homeAttacking = hasAuthoritativeCtx ? (holdWord & (1 << 24)) !== 0 : effOwner === 0;
          const awayAttacking = hasAuthoritativeCtx ? (holdWord & (1 << 25)) !== 0 : effOwner === 1;

          sampleKeysThrough(deadline, sideMode === "away_vs_cpu" ? awayAttacking : homeAttacking,
            sideMode === "local_2p" && awayAttacking);
          latchPadPresses(deadline);
          engine3d.proSide = sideMode === "away_vs_cpu" ? 1 : 0;
          let hIn = { mx: 0, my: 0, ax: 0, ay: 0, btns: 0 };
          let aIn = { mx: 0, my: 0, ax: 0, ay: 0, btns: 0 };
          if (sideMode === "local_2p") {
            hIn = projectInputToCameraBasis(samplePrimaryHumanInput(false, homeAttacking), 0, homeAttacking);
            aIn = projectInputToCameraBasis(sampleSecondaryHumanInput(awayAttacking), 1, awayAttacking);
          } else if (sideMode === "away_vs_cpu") {
            aIn = projectInputToCameraBasis(samplePrimaryHumanInput(true, awayAttacking), 1, awayAttacking);
          } else if (sideMode === "home_vs_cpu") {
            hIn = projectInputToCameraBasis(samplePrimaryHumanInput(true, homeAttacking), 0, homeAttacking);
          }

          // Two-Button: collapse shared pass-family presses into ONE latched bit from match context
          hIn = applyContextPassForSide(hIn, 0, currSimPacked);
          aIn = applyContextPassForSide(aIn, 1, currSimPacked);

          const hSprintBits = (hIn.sprintAnalog || 0) & 0x7f;
          const aSprintBits = (aIn.sprintAnalog || 0) & 0x7f;
          const hQueued = queuedReservedQueue[0].length > 0 ? queuedReservedQueue[0].shift() : 0;
          const aQueued = queuedReservedQueue[1].length > 0 ? queuedReservedQueue[1].shift() : 0;
          const hReserved =
            (hQueued !== 0
              ? hQueued | ((hQueued & 0x8000) !== 0 && homeHuman ? swBits : 0)
              : homeHuman
                ? swBits | gameplayFlags | hSprintBits
                : 0) & 0xffff;
          const aReserved =
            (aQueued !== 0
              ? aQueued | ((aQueued & 0x8000) !== 0 && awayHuman ? swBits : 0)
              : awayHuman
                ? swBits | gameplayFlags | aSprintBits
                : 0) & 0xffff;
          const hBtns = ((hIn.btns & 0xffff) | (hReserved << 16)) >>> 0;
          const aBtns = ((aIn.btns & 0xffff) | (aReserved << 16)) >>> 0;

          previousFaceButtons = (hBtns | aBtns) & 15;
          wasm.sim_tick(hIn.mx, hIn.my, hIn.ax, hIn.ay, hBtns, aIn.mx, aIn.my, aIn.ax, aIn.ay, aBtns);
          const subPacked = readPackedState();
          if (subPacked) {
            currSimPacked = subPacked[3] === 12 ? new Int32Array(subPacked) : recordReplayFrame(subPacked);
            if (simInterpPairBroken(prevSimPacked, currSimPacked)) {
              prevSimPacked = currSimPacked;
            }
          }
          if (subPacked && subPacked[3] !== 12) {
            if (subPacked[15] === 0) {
              if (subPacked[3] === 1) homePossTicks++;
              lastKnownOwnerSide = 0;
            } else if (subPacked[15] === 1) {
              if (subPacked[3] === 1) awayPossTicks++;
              lastKnownOwnerSide = 1;
            }
          }
          if (subPacked && subPacked[17] > 0) {
            drainLiveMatchEvents(subPacked);
          }
          // A rejected substitution emits no event. Release the unused model.
          if ((hQueued | aQueued) & 0x8000) engine3d.discardSubstitute();
          releaseSampledKeys();
          for (const state of padEdges) {
            if (!state?.sample) continue;
            const shoot = controlProfile.attack.shoot;
            state.shotDown = !state.repress && (state.sample.buttons[shoot] || state.pending.has(shoot));
            const deferred = state.repress && state.pending.has(state.repress);
            state.pending.clear();
            if (state.nextPass) {
              state.kick = state.nextPass;
              state.pending.add(state.kick.key);
              state.nextPass = null;
            } else if (deferred) {
              state.pending.add(state.repress);
            } else {
              state.kick = null;
            }
            state.heldAim = null;
            state.fakeStart = null;
            state.repress = null;
            state.flick = null;
          }
        }
      }

      const packed = currSimPacked || readPackedState();
      if (packed) {
        const clockTicks = packed[1];
        const half = packed[2];
        const phase = packed[3];
        const hScore = packed[4];
        const aScore = packed[5];

        if (currentScreen === "match") {
          const penSuffix = lastShootoutScore ? ` (${lastShootoutScore[0]}-${lastShootoutScore[1]}P)` : "";
          setHudText("sb-score", `${hScore} - ${aScore}${penSuffix}`);
          setHudText("sb-half", formatHalfBadge(half, phase));
          const totalSec = Math.floor(clockTicks / 60);
          const mm = String(Math.floor(totalSec / 60)).padStart(2, "0");
          const ss = String(totalSec % 60).padStart(2, "0");
          setHudText("sb-time", `${mm}:${ss}`);
          // Kick-off prompt resolved from the live profile: action -> physical -> glyph for the active device
          setHudText("sb-phase", phase === 0
            ? `KICK OFF · PRESS PASS [${glyphFor(controlProfile, "pass", "attack", promptFamilyForSlot(0))}]`
            : PHASE_LABELS[phase] || "OPEN PLAY");
          updateHudPromptStrip(packed);

          updatePlayerCornerHuds(packed);
          drawPitchRadar(packed);

          if (phase === 12 && !fulltimeShown) {
            openFullTimeSummaryModal();
          }
          if (goalBannerTicks > 0) {
            goalBannerTicks--;
            if (goalBannerTicks === 0) {
              document.getElementById("goal-banner").hidden = true;
            }
          }
        }

        engine3d.proSide = SIDE_MODES[pmSideIdx]?.id === "away_vs_cpu" ? 1 : 0;
        const liveInput = !paused && currentScreen === "match" && SIDE_MODES[pmSideIdx].id !== "cpu_vs_cpu";
        engine3d.renderFrame(packed, null, prevSimPacked || packed, interpAlpha, liveInput, nowMs);
      }
    }
  } else {
    engine3d.renderFrame(null, null, null, 1, false, nowMs);
  }
}

// --- Team Management (Visual Pitch 11 → 5 Formation Board) ---

function ensureClubDraft(roster) {
  const cid = roster.club_id;
  if (!draftLineups[cid] || !draftLineups[cid].dirty) {
    draftLineups[cid] = {
      starterIds: Array.from(roster.starter_ids_5v5 || []),
      formation: roster.formation_5v5 || "1-2-1",
      dirty: false,
    };
  }
  return draftLineups[cid];
}

function roleBadgeMeta(role) {
  if (role === "Goalkeeper") return { label: "GK", cls: "role-gk", order: 0 };
  if (role === "Defender") return { label: "DEF", cls: "role-def", order: 1 };
  if (role === "Midfielder") return { label: "MID", cls: "role-mid", order: 2 };
  return { label: "FWD", cls: "role-fwd", order: 3 };
}

function renderSquadBuilder() {
  if (!latestOverview || !latestOverview.rosters) return;
  const orderedIds = getAvailableClubOrder();
  if (!latestOverview.rosters[activeSquadClub] && orderedIds.length > 0) {
    activeSquadClub = orderedIds[0];
  }
  const roster = latestOverview.rosters[activeSquadClub];
  if (!roster) return;

  const tabsEl = document.getElementById("sq-club-tabs");
  if (tabsEl) {
    tabsEl.innerHTML = "";
    for (const cid of orderedIds) {
      const cr = latestOverview.rosters[cid];
      if (!cr) continue;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `sq-club-tab${cid === activeSquadClub ? " active" : ""}`;
      btn.setAttribute("data-club", cid);
      btn.title = cr.name;
      btn.textContent = cr.short_name || cid.toUpperCase();
      btn.addEventListener("click", () => {
        activeSquadClub = cid;
        swapArmedStarterId = null;
        document.getElementById("squad-save-msg").hidden = true;
        GameAudio.uiTick();
        renderSquadBuilder();
      });
      tabsEl.appendChild(btn);
    }
  }

  const draft = ensureClubDraft(roster);
  document.querySelectorAll(".sq-fmt-pill").forEach((btn) => {
    btn.classList.toggle("active", btn.getAttribute("data-fmt") === draft.formation);
  });

  const byId = new Map(roster.squad.map((p) => [p.footballer_id, p]));
  const selectedMembers = draft.starterIds.map((id) => byId.get(id)).filter(Boolean);
  const gk = selectedMembers.find((m) => m.role === "Goalkeeper");
  const outfield = selectedMembers
    .filter((m) => m.role !== "Goalkeeper")
    .sort((a, b) => roleBadgeMeta(a.role).order - roleBadgeMeta(b.role).order);

  const orderedStarters = [...(gk ? [gk] : []), ...outfield];
  const validFive = Boolean(gk) && outfield.length === 4;

  const pill = document.getElementById("squad-count-pill");
  const saveBtn = document.getElementById("btn-save-lineup");
  const playBtn = document.getElementById("btn-play-with-squad");
  if (validFive) {
    const tag = draft.dirty ? "UNSAVED" : roster.custom_lineup_active ? "SAVED" : "DEFAULT 5";
    pill.textContent = `5 / 5 READY (${tag})`;
    saveBtn.disabled = false;
    playBtn.disabled = false;
  } else {
    pill.textContent = `${orderedStarters.length} / 5 SELECTED`;
    saveBtn.disabled = true;
    playBtn.disabled = true;
  }

  // Render 5 interactive tokens on the 2D Tactical Pitch Board!
  const coords = FORMATION_COORDS_5V5[draft.formation] || FORMATION_COORDS_5V5["1-2-1"];
  const tokensLayer = document.getElementById("tp-tokens-layer");
  tokensLayer.innerHTML = "";
  const kits = resolveMatchKits(roster.club_id, "chelsea", roster.primary_color, "#1d4ed8");

  orderedStarters.slice(0, 5).forEach((m, idx) => {
    const [xp, yp] = coords[idx] || [50, 50];
    const isGk = m.role === "Goalkeeper";
    const bg = isGk ? kits.homeGk.shirt : kits.homeOutfield.shirt;
    const fg = isGk ? kits.homeGk.numberColor : kits.homeOutfield.numberColor;
    const surname = m.name.trim().split(/\s+/).slice(-1)[0].toUpperCase();

    const token = document.createElement("div");
    token.className = `pitch-token${swapArmedStarterId === m.footballer_id ? " swap-armed" : ""}`;
    token.style.left = `${xp}%`;
    token.style.top = `${yp}%`;
    token.innerHTML = `
      <div class="pt-jersey" style="background:${bg};color:${fg}">${m.shirt_number}</div>
      <div class="pt-tag">${surname} · ${m.overall}</div>
    `;
    token.addEventListener("click", () => {
      if (isGk) {
        swapArmedStarterId = null;
      } else {
        swapArmedStarterId = swapArmedStarterId === m.footballer_id ? null : m.footballer_id;
      }
      GameAudio.uiTick(540);
      renderSquadBuilder();
    });
    tokensLayer.appendChild(token);
  });

  // Render full 11-player official squad list
  const listEl = document.getElementById("squad-roster-list");
  listEl.innerHTML = "";
  const selectedSet = new Set(draft.starterIds);

  for (const p of roster.squad) {
    const isSelected = selectedSet.has(p.footballer_id);
    const rb = roleBadgeMeta(p.role);
    const a = p.attributes;
    const attrs =
      p.role === "Goalkeeper"
        ? `GK ${a.goalkeeping} · POS ${a.positioning} · PAS ${a.passing}`
        : `PAC ${a.pace} · SHO ${a.shooting} · PAS ${a.passing} · DRI ${a.dribbling} · DEF ${a.tackling}`;

    const row = document.createElement("div");
    row.className = `squad-player-row${isSelected ? " selected" : ""}`;
    row.innerHTML = `
      <div class="sp-left">
        <span class="sp-shirt">#${p.shirt_number}</span>
        <span class="role-tag ${rb.cls}">${rb.label}</span>
        <span class="sp-name">${p.name}</span>
      </div>
      <div class="sp-right">
        <span class="sp-attrs">${attrs}</span>
        <span class="ovr-pill">${p.overall}</span>
      </div>
    `;

    row.addEventListener("click", () => {
      const msg = document.getElementById("squad-save-msg");
      if (p.role === "Goalkeeper") {
        draft.starterIds = [
          p.footballer_id,
          ...draft.starterIds.filter((id) => {
            const m = byId.get(id);
            return m && m.role !== "Goalkeeper";
          }),
        ];
        msg.hidden = false;
        msg.textContent = `${p.name} locked in at Goalkeeper (5v5 requires 1 GK + 4 Outfielders).`;
        renderSquadBuilder();
        return;
      }

      // Direct swap if a pitch token was armed and user clicked a bench outfielder!
      if (!isSelected && swapArmedStarterId && selectedSet.has(swapArmedStarterId)) {
        draft.starterIds = draft.starterIds.map((id) => (id === swapArmedStarterId ? p.footballer_id : id));
        swapArmedStarterId = null;
        draft.dirty = true;
        msg.hidden = true;
        GameAudio.uiConfirm();
        renderSquadBuilder();
        return;
      }

      if (isSelected) {
        draft.starterIds = draft.starterIds.filter((id) => id !== p.footballer_id);
        if (swapArmedStarterId === p.footballer_id) swapArmedStarterId = null;
        draft.dirty = true;
        msg.hidden = true;
      } else {
        const currentOut = draft.starterIds.filter((id) => {
          const m = byId.get(id);
          return m && m.role !== "Goalkeeper";
        });
        if (currentOut.length >= 4) {
          // Swap out the last outfielder automatically or prompt
          const droppedId = currentOut[currentOut.length - 1];
          draft.starterIds = draft.starterIds.map((id) => (id === droppedId ? p.footballer_id : id));
          const dropped = byId.get(droppedId);
          msg.hidden = false;
          msg.textContent = `Swapped in ${p.name} for ${dropped ? dropped.name : "starter"}.`;
        } else {
          draft.starterIds.push(p.footballer_id);
          msg.hidden = true;
        }
        draft.dirty = true;
      }
      GameAudio.uiTick(560);
      renderSquadBuilder();
    });

    listEl.appendChild(row);
  }
}

async function saveActiveClubLineup() {
  const roster = latestOverview && latestOverview.rosters && latestOverview.rosters[activeSquadClub];
  if (!roster) return false;
  const draft = ensureClubDraft(roster);
  const res = await fetch(
    `/api/worlds/${encodeURIComponent(activeWorldId)}/clubs/${encodeURIComponent(activeSquadClub)}/lineup`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        starter_ids: draft.starterIds,
        formation_5v5: draft.formation,
        actor_id: "part-alex",
      }),
    }
  );
  const out = await res.json();
  const msg = document.getElementById("squad-save-msg");
  msg.hidden = false;
  if (!res.ok) {
    msg.textContent = out.detail || "Could not save lineup";
    return false;
  }
  draft.dirty = false;
  draft.starterIds = Array.from(out.roster.starter_ids_5v5);
  draft.formation = out.roster.formation_5v5;
  msg.textContent = `Saved ${out.roster.name} (${out.roster.formation_5v5}) to active Parallel Season world!`;
  GameAudio.uiConfirm();
  await refreshWorldOverview();
  return true;
}

// --- Parallel Season World Hub Sync ---

// Never poll the season API or rebuild hundreds of fixture cards during play.
async function fetchLiveSeason(world, signal) {
  const url = `/api/worlds/${world}/sync-season?include_overview=true`;
  const active = () => !signal.aborted && world === activeWorldId && ["season", "menu"].includes(currentScreen);
  // Keep cancellation connected through the response body, including
  // when the server sends headers well before the full season arrives.
  const controller = new AbortController();
  const cancel = () => controller.abort();
  signal.addEventListener("abort", cancel, { once: true });
  const timer = setTimeout(cancel, 12000);
  try {
    const opts = { method: "POST", signal: controller.signal };
    let response = await fetch(url, opts);
    // A competing worker may already have committed this refresh.
    if (response.status === 409 && active()) {
      const error = await response.json();
      if (error.code !== "world_revision_conflict" || !active()) return null;
      response = await fetch(url, opts);
    }
    return response.ok && active() ? await response.json() : null;
  } finally {
    clearTimeout(timer);
    signal.removeEventListener("abort", cancel);
  }
}

async function refreshLiveSeason() {
  clearTimeout(seasonTimer);
  const world = activeWorldId;
  if (currentScreen !== "season" && currentScreen !== "menu") return;
  const status = document.getElementById("season-feed");
  status.hidden = world !== DEFAULT_WORLD_ID;
  try {
    if (world === DEFAULT_WORLD_ID) {
      const revision = ++overviewRevision;
      if (!feedStatus) status.textContent = "Checking Premier League fixtures…";
      if (!feedRequest) {
        const { signal } = seasonReads;
        feedRequest = fetchLiveSeason(world, signal)
          .catch(() => null).finally(() => {
            if (!signal.aborted) feedRequest = null;
          });
      }
      const result = await feedRequest;
      if (world !== activeWorldId || !["season", "menu"].includes(currentScreen)) return;
      // Never replace a newer result submission or lineup edit with an older sync.
      if (revision === overviewRevision) {
        const { overview, worlds, ...feed } = result || {};
        feedStatus = feed;
        if (overview && worlds) {
          renderWorldsDropdown(worlds);
          renderWorldOverview(overview);
        } else {
          await refreshWorldOverview();
        }
      }
    } else {
      await refreshWorldOverview();
    }
  } catch {
    status.textContent = "Season host offline · Showing last available data";
  }
  if (currentScreen === "season" && activeWorldId === DEFAULT_WORLD_ID) {
    clearTimeout(seasonTimer);
    seasonTimer = setTimeout(refreshLiveSeason, 61000);
  }
}

function canPlayOfficial(fx) {
  if (!["played_vs_friend", "played_vs_cpu"].includes(fx.result_source)) return false;
  if (fx.state === "in_session") return true;
  const now = Date.now();
  return ["open", "scheduled"].includes(fx.state) &&
    (!fx.window_open_utc || now >= Date.parse(fx.window_open_utc)) &&
    (!fx.window_close_utc || now <= Date.parse(fx.window_close_utc));
}

function renderWorldsDropdown(worlds) {
  const sel = document.getElementById("world-select");
  sel.innerHTML = "";
  for (const w of worlds) {
    const opt = document.createElement("option");
    opt.value = w.id;
    opt.textContent = w.name.includes(w.season_label) ? w.name : `${w.season_label} · ${w.name}`;
    if (w.id === activeWorldId) opt.selected = true;
    sel.appendChild(opt);
  }
}

function buildFixtureCardElement(fx) {
  const isCup = fx.stage !== "league";
  const srcClass =
    fx.result_source === "played_vs_friend"
      ? "src-friend"
      : fx.result_source === "played_vs_cpu"
        ? "src-cpu"
        : fx.result_source === "generated"
          ? "src-generated"
          : "src-imported";

  const isPlayable = canPlayOfficial(fx);
  const live = fx.liveReference;
  const postponed = fx.state === "postponed";
  const isGeneratable = !postponed && fx.state !== "accepted" && fx.result_source === "generated";
  const isAdminPending = fx.state === "awaiting_admin";

  let scoreText = "VS";
  if (fx.state === "accepted") {
    const pen =
      fx.accepted_shootout_home !== null && fx.accepted_shootout_home !== undefined
        ? ` (${fx.accepted_shootout_home}-${fx.accepted_shootout_away}P)`
        : fx.accepted_aet
          ? " (AET)"
          : "";
    scoreText = `${fx.accepted_home_goals} - ${fx.accepted_away_goals}${pen}`;
  } else if (fx.state === "in_session") {
    scoreText = "LIVE";
  } else if (isAdminPending) {
    scoreText = "RULING";
  }

  const stageBadge =
    fx.stage === "cup_sf"
      ? "FA CUP SEMI-FINAL"
      : fx.stage === "cup_final"
        ? "FA CUP FINAL"
        : postponed ? "PL" : `PL R${fx.round} · ${fx.kickoff_utc.slice(0, 10)}`;

  const resultsOnly = activeCompFilter === "results" && !isCup;
  if (resultsOnly) {
    scoreText = live ? (live.score?.join(" - ") ?? "—") : `${fx.real_home_goals} - ${fx.real_away_goals}`;
  }
  const realNote = live?.score
    ? `Real ${live.state} · ${live.score.join("-")}`
    : fx.real_home_goals !== null && fx.real_away_goals !== null
      ? `Real Football: ${fx.real_home_goals}-${fx.real_away_goals}`
      : isCup
        ? "Parallel-Only Divergent Tie"
        : "";

  let actionHtml = `<span>${
    fx.state === "accepted"
      ? fx.accepted_source === "imported"
        ? "Inherited"
        : "Verified"
      : postponed ? "Awaiting new date" : live ? "Awaiting confirmation" : fx.result_source === "imported" ? "Awaiting result" : "Outside playing window"
  }</span>`;
  if (isPlayable && !resultsOnly) {
    actionHtml = `<button class="console-btn console-btn-primary btn-play-fx" type="button" style="font-size:14px;padding:6px 14px">
      ${fx.state === "in_session" ? "RESUME MATCH ▶" : "PLAY OFFICIAL ▶"}
    </button>`;
  } else if (isGeneratable) {
    actionHtml = `<button class="console-btn console-btn-gold btn-gen-fx" type="button" style="font-size:14px;padding:6px 14px">SIM POISSON</button>`;
  } else if (isAdminPending) {
    actionHtml = `<button class="console-btn console-btn-secondary btn-admin-fx" type="button" style="font-size:14px;padding:6px 14px">AWARD 3-0</button>`;
  }

  const card = document.createElement("div");
  card.className = `fixture-card${isCup ? " cup-card" : ""}`;
  const resultStatus = !live ? "Final" : live.state === "live" ? "Live"
    : live.score ? "Provisional" : "Awaiting score";
  const header = resultsOnly
    ? `<time datetime="${fx.kickoff_utc}">${fx.kickoff_utc.slice(0, 10)}</time><span>${resultStatus}</span>`
    : `<span>${stageBadge} · ${fx.state.toUpperCase()}</span>
       <span class="fx-source ${srcClass}">${fx.result_source.replace(/_/g, " ")}</span>`;
  card.innerHTML = `
    <div class="fx-top">${header}</div>
    <div class="fx-mid">
      <span>${fx.home_club.name}</span>
      <span class="fx-score-box">${scoreText}</span>
      <span>${fx.away_club.name}</span>
    </div>
    ${resultsOnly ? "" : `<div class="fx-bottom"><span>${realNote}</span>${actionHtml}</div>`}
  `;

  addClubCrest(card.querySelector(".fx-mid > :first-child"), fx.home_club.club_id || fx.home_club_id);
  addClubCrest(card.querySelector(".fx-mid > :last-child"), fx.away_club.club_id || fx.away_club_id);
  const playBtn = card.querySelector(".btn-play-fx");
  if (playBtn) {
    playBtn.addEventListener("click", () => {
      pendingOfficialFixture = {
        id: fx.id,
        homeClubId: fx.home_club.club_id || fx.home_club_id,
        awayClubId: fx.away_club.club_id || fx.away_club_id,
        stage: fx.stage,
        round: fx.round,
        result_source: fx.result_source,
        stageLabel: stageBadge,
      };
      pmSideIdx = defaultOfficialSideIdx(pendingOfficialFixture);
      GameAudio.uiConfirm();
      navigateTo("prematch");
    });
  }

  const genBtn = card.querySelector(".btn-gen-fx");
  if (genBtn) {
    genBtn.addEventListener("click", async () => {
      await fetch(`/api/fixtures/${encodeURIComponent(fx.id)}/generate`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({}),
      });
      await refreshWorldOverview();
    });
  }

  const adminBtn = card.querySelector(".btn-admin-fx");
  if (adminBtn) {
    adminBtn.addEventListener("click", async () => {
      await fetch(`/api/admin/fixtures/${encodeURIComponent(fx.id)}/resolve`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ home_goals: 3, away_goals: 0, reason: "commissioner walkover" }),
      });
      await refreshWorldOverview();
    });
  }

  return card;
}

function renderFixtureList(data) {
  // Season Fixtures Grid — show open/live/upcoming fixtures chronologically by kickoff_utc first, then completed fixtures newest-first!
  const fxGrid = document.getElementById("fixture-list");
  fxGrid.innerHTML = "";
  const filtered = data.fixtures
    .filter((fx) => {
      if (activeCompFilter === "results") return fx.stage === "league" && (fx.liveReference || fx.real_home_goals != null);
      if (activeCompFilter === "upcoming") return fx.state !== "accepted";
      if (activeCompFilter === "league") return fx.stage === "league";
      if (activeCompFilter === "knockout") return fx.stage !== "league";
      return true;
    })
    .sort((a, b) => {
      if (activeCompFilter === "results") return b.kickoff_utc.localeCompare(a.kickoff_utc);
      if (!!a.liveReference !== !!b.liveReference) return a.liveReference ? -1 : 1;
      const aDone = a.state === "accepted" ? 1 : 0;
      const bDone = b.state === "accepted" ? 1 : 0;
      if (aDone !== bDone) return aDone - bDone;
      if (aDone === 0) {
        const cmpKo = String(a.kickoff_utc || "").localeCompare(String(b.kickoff_utc || ""));
        if (cmpKo !== 0) return cmpKo;
        return a.round - b.round;
      }
      const cmpKoDesc = String(b.kickoff_utc || "").localeCompare(String(a.kickoff_utc || ""));
      if (cmpKoDesc !== 0) return cmpKoDesc;
      return b.round - a.round;
    });
  filtered.forEach((fx) => fxGrid.appendChild(buildFixtureCardElement(fx)));
}

async function refreshWorldOverview() {
  if (currentScreen === "match") return;
  const revision = ++overviewRevision;
  const world = activeWorldId;
  const { signal } = seasonReads;
  const stale = () => signal.aborted || revision !== overviewRevision || world !== activeWorldId;
  try {
    const list = await fetch("/api/worlds", { signal });
    if (stale()) return;
    if (list.ok) {
      const data = await list.json();
      if (!stale()) renderWorldsDropdown(data.worlds);
    }
    if (stale()) return;
    const res = await fetch(`/api/worlds/${encodeURIComponent(world)}/overview`, { signal });
    if (stale()) return;
    if (!res.ok) throw new Error("Season overview unavailable");
    const data = await res.json();
    if (!stale()) renderWorldOverview(data);
  } catch (err) {
    if (!stale()) throw err;
  }
}

const leagueView = document.getElementById("league-view");
function showLeagueTable() {
  const real = leagueView.value === "real";
  document.getElementById("standings-tbody").closest("table").hidden = real;
  document.getElementById("real-table").hidden = !real;
  document.getElementById("btn-rollover-season").hidden = real;
  document.getElementById("table-note").textContent = real
    ? "Confirmed scores only · Ranked by points, goal difference and goals scored · Excludes administrative deductions"
    : "Parallel results and points compared with confirmed Premier League scores";
}
leagueView.addEventListener("change", showLeagueTable);

const playersView = document.getElementById("players-view");
function showPlayerStats() {
  const real = playersView.value === "real";
  document.getElementById("players-tbody").closest("table").hidden = real;
  document.getElementById("real-players-table").hidden = !real;
  const stats = latestOverview?.real_player_stats;
  const note = document.getElementById("players-note");
  if (real) {
    const realPlayers = document.getElementById("real-players");
    realPlayers.replaceChildren();
    for (const p of stats?.players || []) {
      const row = realPlayers.insertRow();
      for (const value of [p.name, p.goals, p.assists, p.saves, p.yellow_cards, p.red_cards]) {
        row.insertCell().textContent = value;
      }
    }
    note.textContent = stats?.fixtures
      ? `FPL breakdowns from ${stats.fixtures} confirmed matches · Linked players only · Includes user-controlled clubs`
      : "No confirmed player breakdowns yet";
  } else {
    note.textContent = "Top 25 by career goals · Inherited records may include demo stats until verified";
  }
}
playersView.addEventListener("change", showPlayerStats);

const footballFeed = document.getElementById("football-feed");
const footballMonth = document.getElementById("football-month");
for (let i = 0; i < 12; i++) {
  const month = new Date(Date.UTC(2026, 6+i, 1));
  const label = month.toLocaleDateString(undefined, { month: "long", year: "numeric", timeZone: "UTC" });
  footballMonth.add(new Option(label, month.toISOString().slice(0,7)));
}
const thisMonth = new Date().toISOString().slice(0,7);
if (thisMonth >= "2026-07" && thisMonth <= "2027-06") footballMonth.value = thisMonth;

function footballRow(item) {
  const row = document.createElement(item.url ? "a" : "div");
  if (item.url) {
    row.href = item.url;
    row.target = "_blank";
    row.rel = "noopener noreferrer";
  }
  const stamp = document.createElement("time");
  stamp.dateTime = item.date;
  stamp.textContent = new Date(item.date).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
  const label = document.createElement("span");
  const score = item.home_goals == null ? "vs" : `${item.home_goals} – ${item.away_goals}`;
  label.textContent = item.headline || `${item.home}  ${score}  ${item.away}`;
  row.append(stamp, label);
  if (item.status) {
    const status = document.createElement("strong");
    status.textContent = [item.round, item.status].filter(Boolean).join(" · ");
    row.append(status);
  }
  return row;
}

let footballRequest, footballTimer;
async function refreshFootball() {
  clearTimeout(footballTimer);
  footballRequest?.abort();
  if (currentScreen !== "season" || document.getElementById("spane-football").hidden) return;
  const controller = footballRequest = new AbortController();
  const status = document.getElementById("football-status");
  const list = document.getElementById("football-items");
  const news = footballFeed.value === "news";
  const slug = footballFeed.selectedOptions[0].dataset.slug;
  document.getElementById("football-source").href = news
    ? "https://www.espn.com/soccer/league/_/name/eng.1"
    : `https://www.espn.com/soccer/scoreboard/_/league/${slug}`;
  footballMonth.hidden = news;
  document.getElementById("football-recent").hidden = !news;
  const params = new URLSearchParams({feed: footballFeed.value});
  if (!news) params.set("month", footballMonth.value);
  if (list.dataset.query !== params.toString()) {
    list.dataset.query = params.toString();
    list.replaceChildren();
    status.textContent = "Checking ESPN…";
  }
  try {
    const res = await fetch(`/api/football-updates?${params}`, { signal: controller.signal });
    if (!res.ok) throw new Error("Update unavailable");
    const data = await res.json();
    if (controller.signal.aborted) return;
    if (!data.items) throw new Error("No saved update");
    const time = new Date(data.checked).toLocaleString();
    status.textContent = data.available ? `ESPN · Checked ${time}` : `ESPN unavailable · Saved update from ${time}`;
    if (!data.items.length) status.textContent += news ? " · No headlines returned" : " · No matches listed for this month";
    list.replaceChildren(...data.items.map(footballRow));
  } catch {
    if (!controller.signal.aborted) {
      status.textContent = list.childElementCount ? "ESPN unavailable · Showing previous update" : "ESPN unavailable · Unable to check this feed";
    }
  } finally {
    if (!controller.signal.aborted) footballTimer = setTimeout(refreshFootball, 61000);
  }
}
footballFeed.addEventListener("change", refreshFootball);
footballMonth.addEventListener("change", refreshFootball);

function renderWorldOverview(data) {
  latestOverview = data;
  const recent = data.fixtures.filter(f => f.stage === "league" && f.real_home_goals != null && f.kickoff_utc)
    .sort((a, b) => b.kickoff_utc.localeCompare(a.kickoff_utc)).slice(0, 6);
  document.getElementById("football-finals").replaceChildren(...recent.map(f => footballRow({
    date: f.kickoff_utc, home: f.home_club?.name || f.home_club_id, away: f.away_club?.name || f.away_club_id,
    home_goals: f.real_home_goals, away_goals: f.real_away_goals, status: "FT",
  })));
  if (data.world.id === DEFAULT_WORLD_ID) {
    const status = document.getElementById("season-feed");
    const league = data.fixtures.filter(fx => fx.stage === "league");
    const finals = league.filter(fx => fx.real_home_goals != null).length;
    const ongoing = feedStatus?.ongoing || {};
    for (const fx of league) fx.liveReference = ongoing[fx.id];
    const source = feedStatus?.available
      ? `${feedStatus.provider} · checked ${new Date(feedStatus.checked).toLocaleString()} · ${feedStatus.coverage}/380 fixtures`
      : "Feed unavailable · Saved season";
    const storage = data.temporary_storage ? " · Temporary server storage — career changes may expire" : "";
    status.textContent = `${source} · ${finals} confirmed · ${Object.keys(ongoing).length} awaiting confirmation${storage}`;
  }

  const hasSeasonInName = String(data.world.name || "").includes(String(data.world.season_label || ""));
  document.getElementById("top-world-chip").textContent = hasSeasonInName
    ? data.world.name.toUpperCase()
    : `${data.world.season_label} · ${data.world.name}`;
  document.getElementById("world-name").textContent = hasSeasonInName
    ? data.world.name
    : `${data.world.name} (${data.world.season_label})`;

  const repLabel = data.assignments
    .map((a) => `${a.club_id.toUpperCase()} (${a.participant_name.split(" ")[0]})`)
    .join(", ");
  document.getElementById("world-meta").textContent = `Represented: ${repLabel || "None"}`;

  // Main Menu Spotlight Card (Next Playable Official Fixture chronologically by kickoff_utc + Mini Standings)
  const nextPlayable = data.fixtures
    .filter(canPlayOfficial)
    .sort((a, b) => String(a.kickoff_utc || "").localeCompare(String(b.kickoff_utc || "")))[0];
  const hubMatchup = document.getElementById("hub-next-matchup");
  const hubMeta = document.getElementById("hub-next-meta");
  const hubPlayBtn = document.getElementById("btn-hub-play-official");

  if (nextPlayable) {
    hubPlayBtn.textContent = "PLAY OFFICIAL MATCH ▶";
    const stg =
      nextPlayable.stage === "cup_sf"
        ? "FA Parallel Cup Semi-Final"
        : nextPlayable.stage === "cup_final"
          ? "FA Parallel Cup Final"
          : `Premier League · Round ${nextPlayable.round}`;
    const home = document.createElement("span");
    const away = document.createElement("span");
    home.textContent = nextPlayable.home_club.short_name;
    away.textContent = nextPlayable.away_club.short_name;
    addClubCrest(home, nextPlayable.home_club.club_id || nextPlayable.home_club_id);
    addClubCrest(away, nextPlayable.away_club.club_id || nextPlayable.away_club_id);
    hubMatchup.replaceChildren(home, " vs ", away);
    hubMeta.textContent = `${stg} · ${nextPlayable.result_source.replace(/_/g, " ").toUpperCase()}`;
    hubPlayBtn.disabled = false;
    hubPlayBtn.onclick = () => {
      pendingOfficialFixture = {
        id: nextPlayable.id,
        homeClubId: nextPlayable.home_club.club_id || nextPlayable.home_club_id,
        awayClubId: nextPlayable.away_club.club_id || nextPlayable.away_club_id,
        stage: nextPlayable.stage,
        round: nextPlayable.round,
        result_source: nextPlayable.result_source,
        stageLabel: stg.toUpperCase(),
      };
      pmSideIdx = defaultOfficialSideIdx(pendingOfficialFixture);
      GameAudio.uiConfirm();
      navigateTo("prematch");
    };
  } else {
    hubMatchup.textContent = "NO OPEN MATCH";
    hubMeta.textContent = "Check playing windows and fixtures in the season hub";
    hubPlayBtn.disabled = false;
    hubPlayBtn.textContent = "OPEN PARALLEL SEASON HUB ▶";
    hubPlayBtn.onclick = () => navigateTo("season");
  }

  const miniTbody = document.querySelector("#hub-mini-standings tbody");
  const topSix = data.standings.slice(0, 6);
  const extraRep = data.standings.filter((r) => r.position > 6 && r.represented);
  const miniRows = [];
  for (const r of topSix) {
    miniRows.push(`
      <tr>
        <td>${r.position}</td>
        <td><strong>${r.short_name}</strong> ${r.represented ? "★" : ""}</td>
        <td>${r.played}</td>
        <td>${r.gd > 0 ? `+${r.gd}` : r.gd}</td>
        <td><strong>${r.points}</strong></td>
      </tr>`);
  }
  if (extraRep.length > 0) {
    if (extraRep[0].position > 7) {
      miniRows.push(`<tr><td colspan="5" style="text-align:center;opacity:0.45;padding:2px 0">· · ·</td></tr>`);
    }
    for (const r of extraRep) {
      miniRows.push(`
        <tr>
          <td>${r.position}</td>
          <td><strong>${r.short_name}</strong> ★</td>
          <td>${r.played}</td>
          <td>${r.gd > 0 ? `+${r.gd}` : r.gd}</td>
          <td><strong>${r.points}</strong></td>
        </tr>`);
    }
  }
  miniTbody.innerHTML = miniRows.join("");
  const visibleClubs = topSix.concat(extraRep);
  miniTbody.querySelectorAll("td:nth-child(2) strong").forEach((label, index) =>
    addClubCrest(label, visibleClubs[index].club_id));

  if (currentScreen !== "season") {
    if (currentScreen === "prematch") renderPreMatchScreen();
    if (currentScreen === "squad") renderSquadBuilder();
    return;
  }

  // Honours banner
  const honStrip = document.getElementById("honours-strip");
  if (data.honours && data.honours.length > 0) {
    honStrip.hidden = false;
    honStrip.innerHTML = data.honours
      .map((h) => `<span>🏆 <strong>${h.category.replace(/_/g, " ").toUpperCase()}:</strong> ${h.winner_name}</span>`)
      .join("");
  } else {
    honStrip.hidden = true;
  }

  renderFixtureList(data);

  // FA Parallel Cup Bracket Grid
  const cupGrid = document.getElementById("cup-bracket-container");
  cupGrid.innerHTML = "";
  data.fixtures.filter((fx) => fx.stage !== "league").forEach((fx) => cupGrid.appendChild(buildFixtureCardElement(fx)));

  // League Standings Table
  const stBody = document.getElementById("standings-tbody");
  stBody.innerHTML = data.standings
    .map((r) => {
      const d = r.delta_vs_real;
      const dHtml = d > 0 ? `<span class="pos-delta">+${d}</span>` : d < 0 ? `<span class="neg-delta">${d}</span>` : "0";
      return `
        <tr>
          <td>${r.position}</td>
          <td><strong>${r.club_name || r.name}</strong> ${r.represented ? "🎮" : ""}</td>
          <td>${r.played}</td>
          <td>${r.won} - ${r.drawn} - ${r.lost}</td>
          <td>${r.gd > 0 ? `+${r.gd}` : r.gd}</td>
          <td>${r.inherited_points}</td>
          <td>${r.earned_points}</td>
          <td><strong>${r.points}</strong></td>
          <td>${r.real_position ?? "–"}</td>
          <td>${r.real_reference_points}</td>
          <td>${dHtml}</td>
        </tr>`;
    })
    .join("");

  data.standings.forEach((r, index) => addClubCrest(stBody.rows[index].cells[1].firstElementChild, r.club_id));

  const realBody = document.getElementById("real-standings");
  realBody.replaceChildren();
  for (const r of data.real_standings || []) {
    const row = realBody.insertRow();
    for (const value of [r.position, r.club_name, r.played, r.won, r.drawn, r.lost, r.gf, r.ga, r.gd, r.points]) {
      row.insertCell().textContent = value;
    }
    addClubCrest(row.cells[1], r.club_id);
  }
  leagueView.disabled = !data.real_standings?.length;
  if (leagueView.disabled) leagueView.value = "parallel";
  showLeagueTable();

  // Top Scorers & Player Stats
  document.getElementById("players-tbody").innerHTML = data.players
    .map(
      (p) => `
      <tr>
        <td><strong>${p.name}</strong></td>
        <td>${p.club_short}</td>
        <td>${p.inherited.goals}G · ${p.inherited.assists}A</td>
        <td>${p.earned.goals}G · ${p.earned.assists}A</td>
        <td><strong>${p.combined.goals}G · ${p.combined.assists}A</strong></td>
        <td>${p.combined.skill_moves || 0}★ · ${p.combined.saves} SV</td>
      </tr>`
    )
    .join("");

  playersView.disabled = data.world.id !== DEFAULT_WORLD_ID;
  if (playersView.disabled) playersView.value = "parallel";
  showPlayerStats();

  // Commissioner Appointments & Ledger
  const apptList = document.getElementById("appointment-list");
  apptList.innerHTML = "";
  for (const ap of data.appointments || []) {
    const li = document.createElement("li");
    li.innerHTML = `
      <span>${ap.fixture_id} · ${ap.proposed_at_utc} (${ap.state.toUpperCase()})</span>
      ${ap.state === "proposed" ? `<button class="console-btn console-btn-primary btn-acc" type="button" style="font-size:12px;padding:4px 10px">ACCEPT</button>` : ""}
    `;
    const btn = li.querySelector(".btn-acc");
    if (btn) {
      btn.addEventListener("click", async () => {
        await fetch(`/api/appointments/${encodeURIComponent(ap.id)}/respond`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ responder_id: "part-sam", accept: true }),
        });
        await refreshWorldOverview();
      });
    }
    apptList.appendChild(li);
  }

  document.getElementById("event-count").textContent = String(data.total_events);
  document.getElementById("ledger-list").innerHTML = data.recent_events
    .map((ev) => `<li><span>#${ev.seq} <strong>${ev.type}</strong></span><span>${ev.aggregate_id}</span></li>`)
    .join("");

}

// --- UI Event Wiring ---

document.getElementById("btn-press-start").addEventListener("click", () => {
  GameAudio.uiConfirm();
  navigateTo("menu");
});

document.getElementById("btn-home-logo").addEventListener("click", () => {
  GameAudio.uiTick(440);
  navigateTo("menu");
});

document.getElementById("btn-audio-toggle").addEventListener("click", (ev) => {
  const on = GameAudio.toggle();
  ev.currentTarget.textContent = on ? "SFX: ON" : "SFX: MUTED";
});

document.querySelectorAll(".hub-blade").forEach((blade, idx) => {
  blade.addEventListener("mouseenter", () => {
    focusedBladeIdx = idx;
    document.querySelectorAll(".hub-blade").forEach((b, i) => b.classList.toggle("focused", i === idx));
  });
  blade.addEventListener("click", () => triggerHubBlade(blade.getAttribute("data-nav")));
});

document.getElementById("btn-hub-full-table").addEventListener("click", () => {
  GameAudio.uiConfirm();
  navigateTo("season");
  document.querySelector('[data-stab="standings"]').click();
});

// Pre-Match Steppers
function stepClub(current, dir, avoid) {
  const order = getAvailableClubOrder();
  if (order.length === 0) return current;
  let idx = order.indexOf(current);
  if (idx < 0) idx = 0;
  for (let i = 0; i < order.length; i++) {
    idx = (idx + dir + order.length) % order.length;
    if (order[idx] !== avoid) return order[idx];
  }
  return order[0];
}

function stepSideMode(dir) {
  const allowed = getAllowedOfficialSideIndices(pendingOfficialFixture);
  let pos = allowed.indexOf(pmSideIdx);
  if (pos < 0) pos = 0;
  pos = (pos + dir + allowed.length) % allowed.length;
  pmSideIdx = allowed[pos];
}

document.getElementById("pm-home-prev").addEventListener("click", () => {
  pmHomeClub = stepClub(pmHomeClub, -1, pmAwayClub);
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-home-next").addEventListener("click", () => {
  pmHomeClub = stepClub(pmHomeClub, 1, pmAwayClub);
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-away-prev").addEventListener("click", () => {
  pmAwayClub = stepClub(pmAwayClub, -1, pmHomeClub);
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-away-next").addEventListener("click", () => {
  pmAwayClub = stepClub(pmAwayClub, 1, pmHomeClub);
  GameAudio.uiTick();
  renderPreMatchScreen();
});

document.getElementById("pm-side-prev").addEventListener("click", () => {
  stepSideMode(-1);
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-side-next").addEventListener("click", () => {
  stepSideMode(1);
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-fmt-prev").addEventListener("click", () => {
  pmFmtIdx = (pmFmtIdx - 1 + FORMAT_OPTIONS.length) % FORMAT_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-fmt-next").addEventListener("click", () => {
  pmFmtIdx = (pmFmtIdx + 1) % FORMAT_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-dur-prev").addEventListener("click", () => {
  pmDurIdx = (pmDurIdx - 1 + DURATION_OPTIONS.length) % DURATION_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-dur-next").addEventListener("click", () => {
  pmDurIdx = (pmDurIdx + 1) % DURATION_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-diff-prev").addEventListener("click", () => {
  pmDiffIdx = (pmDiffIdx - 1 + DIFF_OPTIONS.length) % DIFF_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-diff-next").addEventListener("click", () => {
  pmDiffIdx = (pmDiffIdx + 1) % DIFF_OPTIONS.length;
  GameAudio.uiTick();
  renderPreMatchScreen();
});
document.getElementById("pm-cam-prev").addEventListener("click", () => {
  cycleMatchCamera(-1);
  renderPreMatchScreen();
});
document.getElementById("pm-cam-next").addEventListener("click", () => {
  cycleMatchCamera();
  renderPreMatchScreen();
});
document.getElementById("pm-wx-prev").addEventListener("click", () => {
  const modes = ["night", "day", "rain"];
  const cur = modes.indexOf(engine3d.weatherMode);
  engine3d.setWeatherPreset(modes[(cur - 1 + modes.length) % modes.length]);
  syncWeatherLabels();
  GameAudio.uiTick(560);
});
document.getElementById("pm-wx-next").addEventListener("click", () => {
  cycleMatchWeather();
});
document.getElementById("pm-sw-prev").addEventListener("click", () => {
  stepAutoSwitch(-1);
});
document.getElementById("pm-sw-next").addEventListener("click", () => {
  stepAutoSwitch(1);
});
document.getElementById("pm-preset-prev").addEventListener("click", () => {
  stepControlPreset(-1);
});
document.getElementById("pm-preset-next").addEventListener("click", () => {
  stepControlPreset(1);
});
document.getElementById("pm-def-prev").addEventListener("click", () => {
  toggleDefendingMode();
});
document.getElementById("pm-def-next").addEventListener("click", () => {
  toggleDefendingMode();
});

document.getElementById("btn-pm-back").addEventListener("click", () => {
  GameAudio.uiTick(380);
  navigateTo(pendingOfficialFixture ? "season" : "menu");
});
document.getElementById("btn-pm-squads").addEventListener("click", () => {
  activeSquadClub = SIDE_MODES[pmSideIdx].id === "away_vs_cpu" ? pmAwayClub : pmHomeClub;
  GameAudio.uiConfirm();
  navigateTo("squad");
});
document.getElementById("btn-pm-kickoff").addEventListener("click", () => launchSelectedMatch());

// Squad Screen Controls
document.querySelectorAll(".sq-club-tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    activeSquadClub = btn.getAttribute("data-club");
    swapArmedStarterId = null;
    document.getElementById("squad-save-msg").hidden = true;
    GameAudio.uiTick();
    renderSquadBuilder();
  });
});

document.querySelectorAll(".sq-fmt-pill").forEach((btn) => {
  btn.addEventListener("click", () => {
    const roster = latestOverview && latestOverview.rosters && latestOverview.rosters[activeSquadClub];
    if (!roster) return;
    const draft = ensureClubDraft(roster);
    draft.formation = btn.getAttribute("data-fmt");
    draft.dirty = true;
    GameAudio.uiTick();
    renderSquadBuilder();
  });
});

document.getElementById("btn-reset-lineup-default").addEventListener("click", () => {
  const roster = latestOverview && latestOverview.rosters && latestOverview.rosters[activeSquadClub];
  if (!roster) return;
  draftLineups[activeSquadClub] = {
    starterIds: roster.squad.filter((m) => m.default_starter_5v5).map((m) => m.footballer_id),
    formation: "1-2-1",
    dirty: true,
  };
  swapArmedStarterId = null;
  GameAudio.uiTick();
  renderSquadBuilder();
});

document.getElementById("btn-save-lineup").addEventListener("click", () => saveActiveClubLineup());

document.getElementById("btn-play-with-squad").addEventListener("click", async () => {
  const ok = await saveActiveClubLineup();
  if (!ok) return;
  pendingOfficialFixture = null;
  pmHomeClub = activeSquadClub;
  if (pmAwayClub === pmHomeClub) {
    pmAwayClub = stepClub(pmHomeClub, 1, pmHomeClub);
  }
  pmFmtIdx = 0;
  navigateTo("prematch");
});

document.getElementById("btn-sq-back").addEventListener("click", () => {
  GameAudio.uiTick(380);
  navigateTo(previousScreen === "prematch" ? "prematch" : "menu");
});

// Parallel Season Hub Sub-Tabs & Actions
document.querySelectorAll(".season-tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".season-tab").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".season-pane").forEach((p) => (p.hidden = true));
    btn.classList.add("active");
    const target = document.getElementById(`spane-${btn.getAttribute("data-stab")}`);
    if (target) target.hidden = false;
    refreshFootball();
    GameAudio.uiTick();
  });
});

document.querySelectorAll(".comp-pill").forEach((pill) => {
  pill.addEventListener("click", () => {
    document.querySelectorAll(".comp-pill").forEach((p) => p.classList.remove("active"));
    pill.classList.add("active");
    activeCompFilter = pill.getAttribute("data-comp");
    GameAudio.uiTick();
    if (latestOverview?.world.id === activeWorldId) renderFixtureList(latestOverview);
  });
});

document.getElementById("world-select").addEventListener("change", (ev) => {
  activeWorldId = ev.currentTarget.value;
  recoverOfficialResults();
  Object.keys(draftLineups).forEach((k) => delete draftLineups[k]);
  refreshLiveSeason();
});

document.getElementById("btn-advance-cup").addEventListener("click", async () => {
  const msg = document.getElementById("cup-divergence-msg");
  const comps = (latestOverview && latestOverview.competitions) || [];
  const cup = comps.find((c) => c.kind === "knockout");
  const cupId = cup ? cup.id : DEFAULT_CUP_ID;
  const res = await fetch(
    `/api/worlds/${encodeURIComponent(activeWorldId)}/competitions/${encodeURIComponent(cupId)}/advance`,
    { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({}) }
  );
  const out = await res.json();
  msg.hidden = false;
  msg.textContent = res.ok
    ? out.diverged_from_real_world
      ? `Parallel Divergence! Created Parallel-Only Final: ${out.final_fixture.home_club_id.toUpperCase()} vs ${out.final_fixture.away_club_id.toUpperCase()}`
      : `Created Final: ${out.final_fixture.home_club_id.toUpperCase()} vs ${out.final_fixture.away_club_id.toUpperCase()}`
    : out.detail || "Complete both Semi-Finals first!";
  await refreshWorldOverview();
});

document.getElementById("btn-rollover-season").addEventListener("click", async () => {
  const res = await fetch(`/api/worlds/${encodeURIComponent(activeWorldId)}/rollover`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ next_season_label: "2027/28" }),
  });
  const out = await res.json();
  const box = document.getElementById("rollover-msg");
  box.hidden = false;
  box.textContent = res.ok
    ? `Season Completed! Awarded ${out.honours.length} honours & created next season (${out.next_world.season_label}).`
    : out.detail || "Rollover failed";
  await refreshWorldOverview();
});

document.getElementById("btn-propose-appt").addEventListener("click", async () => {
  await fetch("/api/fixtures/fix-mw16-ars-mun/appointments", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ proposed_by: "part-alex", proposed_at_utc: "2026-12-20T16:30:00Z" }),
  });
  await refreshWorldOverview();
});

document.getElementById("btn-test-gate").addEventListener("click", async () => {
  const res = await fetch(`/api/worlds/${encodeURIComponent(activeWorldId)}/ingest/result`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ fixture_id: "fix-mw16-ars-mun", home_goals: 1, away_goals: 4, events: [] }),
  });
  const out = await res.json();
  const box = document.getElementById("gate-msg");
  box.hidden = false;
  box.textContent = `Proposal Gate Decision: ${String(out.decision).toUpperCase()} (${out.reason})`;
  await refreshWorldOverview();
});

document.getElementById("btn-reset-world").addEventListener("click", async () => {
  const res = await fetch(`/api/worlds/${encodeURIComponent(DEFAULT_WORLD_ID)}/reset-demo`, { method: "POST" });
  const box = document.getElementById("gate-msg");
  box.hidden = false;
  if (!res.ok) {
    box.textContent = "Demo reset is disabled in production mode.";
    return;
  }
  activeWorldId = DEFAULT_WORLD_ID;
  box.textContent = "Demo world reset. Refreshing Premier League fixtures…";
  await refreshLiveSeason();
});

document.getElementById("btn-season-back").addEventListener("click", () => {
  GameAudio.uiTick(380);
  navigateTo("menu");
});

// Controllers & Cartridge Screen Actions
(() => {
  const profSel = document.getElementById("pad-profile-select");
  if (profSel) {
    try {
      const savedProf = localStorage.getItem(PAD_PROFILE_STORAGE_KEY);
      if (savedProf && Array.from(profSel.options).some((o) => o.value === savedProf)) {
        profSel.value = savedProf;
      } else if (customPadMap) {
        profSel.value = "custom";
      }
    } catch (_e) {}
    profSel.addEventListener("change", () => {
      try {
        localStorage.setItem(PAD_PROFILE_STORAGE_KEY, profSel.value);
      } catch (_e) {}
      renderControlBindingLists();
      GameAudio.uiTick(500);
    });
  }

  const webHidBtn = document.getElementById("btn-pair-webhid");
  if (webHidBtn && navigator.hid && typeof navigator.hid.requestDevice === "function") {
    webHidBtn.hidden = false;
    webHidBtn.addEventListener("click", () => pairWebHidUsbReceiver());
  }

  const calibBtn = document.getElementById("btn-calibrate-pad");
  if (calibBtn) {
    calibBtn.addEventListener("click", () => {
      GameAudio.uiTick(520);
      startPadCalibration();
    });
  }

  const skipBtn = document.getElementById("btn-calib-skip");
  if (skipBtn) {
    skipBtn.addEventListener("click", () => {
      if (!calibState) return;
      calibState.stepIdx++;
      calibState.waitingRelease = true;
      GameAudio.uiTick(440);
      advanceOrFinishCalibration();
    });
  }

  const cancelBtn = document.getElementById("btn-calib-cancel");
  if (cancelBtn) {
    cancelBtn.addEventListener("click", () => {
      calibState = null;
      const banner = document.getElementById("pad-calib-banner");
      if (banner) banner.hidden = true;
      GameAudio.uiTick(360);
    });
  }

  // FIFA 10-12 Control Settings Panel (Screen 5 + Pause Drawer shared `data-cset` selects!)
  document.querySelectorAll("select[data-cset]").forEach((sel) => {
    sel.addEventListener("change", () => {
      const key = sel.getAttribute("data-cset");
      if (key) applyControlSettingChange(key, sel.value);
    });
  });

  const rebindCancel = document.getElementById("btn-rebind-cancel");
  if (rebindCancel) {
    rebindCancel.addEventListener("click", () => {
      rebindState = null;
      const banner = document.getElementById("rebind-capture-banner");
      if (banner) banner.hidden = true;
      renderControlBindingLists();
      GameAudio.uiTick(360);
    });
  }

  const showProfileToast = (text) => {
    const t = document.getElementById("ctrl-profile-toast");
    if (!t) return;
    t.textContent = text;
    t.hidden = false;
  };

  const exportBtn = document.getElementById("btn-ctrl-export-json");
  if (exportBtn) {
    exportBtn.addEventListener("click", () => {
      // Canonical snake_case schema v2 (shared/schemas/control_profile.schema.json) — travels on the cartridge
      const blob = new Blob([exportControlProfileJson()], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `psfc-controls-${controlProfile.preset}.json`;
      a.click();
      URL.revokeObjectURL(url);
      showProfileToast(`Exported control profile JSON (${controlProfile.preset.toUpperCase()}).`);
      GameAudio.uiConfirm();
    });
  }

  const importBtn = document.getElementById("btn-ctrl-import-json");
  const importInput = document.getElementById("input-ctrl-import-file");
  if (importBtn && importInput) {
    importBtn.addEventListener("click", () => importInput.click());
    importInput.addEventListener("change", async () => {
      const file = importInput.files && importInput.files[0];
      if (!file) return;
      try {
        const text = await file.text();
        importControlProfileJson(text);
        showProfileToast(`Imported control profile JSON (${controlProfile.preset.toUpperCase()}).`);
        GameAudio.uiConfirm();
      } catch (_err) {
        showProfileToast("Invalid control profile JSON file.");
      } finally {
        importInput.value = "";
      }
    });
  }

  const resetBtn = document.getElementById("btn-ctrl-reset-defaults");
  if (resetBtn) {
    resetBtn.addEventListener("click", () => {
      setFastCharge(false);
      controlProfile = createDefaultControlProfile("classic");
      rebindState = null;
      const banner = document.getElementById("rebind-capture-banner");
      if (banner) banner.hidden = true;
      saveControlProfile();
      enqueueControlSettingsSync();
      syncControlSettingsUi();
      showProfileToast("Reset to FIFA 10–12 Classic defaults (Tactical Defending, Analog Sprint ON).");
      GameAudio.uiConfirm();
    });
  }
})();

document.getElementById("cart-device-select").addEventListener("change", (ev) => {
  const isAlex = ev.currentTarget.value.includes("alex");
  document.getElementById("cart-title-display").textContent = isAlex
    ? "ALEX · MANCHESTER UNITED"
    : "SAM · ARSENAL";
});

document.getElementById("btn-sync-cartridge").addEventListener("click", async () => {
  const [participantId, deviceId] = document.getElementById("cart-device-select").value.split("|");
  const profSel = document.getElementById("pad-profile-select");
  const res = await fetch(`/api/worlds/${encodeURIComponent(activeWorldId)}/cartridge/sync`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      participant_id: participantId,
      device_id: deviceId,
      camera_preset: engine3d.cameraMode,
      controller_profile: {
        layout: profSel ? profSel.value : "auto",
        custom_map: customPadMap || null,
        // Canonical schema form; `fifa_profile` kept as an alias for older hosts/clients.
        control_profile: profileToCanonical(controlProfile),
        fifa_profile: profileToCanonical(controlProfile),
      },
    }),
  });
  const out = await res.json();
  const box = document.getElementById("cartridge-msg");
  box.hidden = false;
  if (!res.ok) {
    box.textContent = out.detail || "Cartridge sync failed";
    return;
  }
  latestSyncedEnvelope = out.envelope;
  document.getElementById("btn-verify-cartridge").disabled = false;
  document.getElementById("btn-download-cartridge").disabled = false;
  document.getElementById("cart-rev-display").textContent =
    `REV #${out.envelope.manifest.revision} · SEQ #${out.envelope.manifest.world.last_event_seq}`;
  box.textContent = `Synced ${deviceId} (Rev #${out.envelope.manifest.revision}) with Ed25519/HMAC signature.`;
  GameAudio.uiConfirm();
});

document.getElementById("btn-verify-cartridge").addEventListener("click", async () => {
  if (!latestSyncedEnvelope) return;
  const res = await fetch("/api/cartridge/verify", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ envelope: latestSyncedEnvelope }),
  });
  const out = await res.json();
  const box = document.getElementById("cartridge-msg");
  box.hidden = false;
  box.textContent = `Verification: ${out.valid ? "AUTHENTIC CARTRIDGE" : "TAMPERED"} · Rev #${out.revision}`;
});

document.getElementById("btn-download-cartridge").addEventListener("click", () => {
  if (!latestSyncedEnvelope) return;
  const blob = new Blob([JSON.stringify(latestSyncedEnvelope, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${latestSyncedEnvelope.manifest.device_id}.psfc.json`;
  a.click();
  URL.revokeObjectURL(url);
});

document.getElementById("btn-ctrl-back").addEventListener("click", () => {
  rebindState = null;
  const banner = document.getElementById("rebind-capture-banner");
  if (banner) banner.hidden = true;
  GameAudio.uiTick(380);
  navigateTo("menu");
});

// Match HUD, Pause & Replay Buttons
document.getElementById("btn-hud-zoom-out").addEventListener("click", () => {
  engine3d.adjustZoom(0.09);
  GameAudio.uiTick(440);
});
document.getElementById("btn-hud-zoom-in").addEventListener("click", () => {
  engine3d.adjustZoom(-0.09);
  GameAudio.uiTick(560);
});
document.getElementById("btn-hud-sw").addEventListener("click", () => stepAutoSwitch(1));
document.getElementById("btn-hud-prompts")?.addEventListener("click", () => setHudPromptsEnabled(!hudPromptsEnabled));
setHudPromptsEnabled(hudPromptsEnabled);
document.getElementById("btn-hud-wx").addEventListener("click", cycleMatchWeather);
document.getElementById("btn-hud-cam").addEventListener("click", cycleMatchCamera);
document.getElementById("btn-hud-replay").addEventListener("click", toggleInstantReplay);
document.getElementById("btn-hud-pause").addEventListener("click", togglePauseModal);

document.getElementById("btn-pause-resume").addEventListener("click", togglePauseModal);
document.getElementById("btn-pause-subs-toggle").addEventListener("click", () => togglePauseSubsDrawer());
const pauseCtrlToggleBtn = document.getElementById("btn-pause-ctrl-toggle");
if (pauseCtrlToggleBtn) {
  pauseCtrlToggleBtn.addEventListener("click", () => togglePauseCtrlDrawer());
}
document.getElementById("btn-pause-replay").addEventListener("click", toggleInstantReplay);
document.getElementById("btn-pause-sw").addEventListener("click", () => stepAutoSwitch(1));
document.getElementById("btn-pause-cam").addEventListener("click", cycleMatchCamera);
document.getElementById("btn-pause-wx").addEventListener("click", cycleMatchWeather);
document.getElementById("btn-subs-home").addEventListener("click", () => {
  subsSide = 0;
  subsArmedSlot = null;
  GameAudio.uiTick(500);
  renderPauseSubsPanel();
});
document.getElementById("btn-subs-away").addEventListener("click", () => {
  subsSide = 1;
  subsArmedSlot = null;
  GameAudio.uiTick(500);
  renderPauseSubsPanel();
});
document.getElementById("btn-pause-sim").addEventListener("click", () => {
  if (!wasm) return;
  paused = false;
  document.getElementById("pause-modal").hidden = true;
  wasm.sim_auto_step(90000);
  resetSimInterpState();
  const p = readPackedState();
  drainLiveMatchEvents(p);
  openFullTimeSummaryModal();
});
document.getElementById("btn-pause-quit").addEventListener("click", () => {
  paused = false;
  document.getElementById("pause-modal").hidden = true;
  navigateTo(activeOfficialSession ? "season" : "menu");
});

document.getElementById("replay-scrub").addEventListener("input", (ev) => {
  replayCursor = parseFloat(ev.currentTarget.value) || 0;
  replaySeek = true;
});
document.getElementById("btn-replay-cam").addEventListener("click", (ev) => {
  replayCamIdx = (replayCamIdx + 1) % REPLAY_CAM_MODES.length;
  ev.currentTarget.textContent = REPLAY_CAM_LABELS[REPLAY_CAM_MODES[replayCamIdx]];
  GameAudio.uiTick();
});
document.getElementById("btn-replay-exit").addEventListener("click", exitInstantReplay);

document.getElementById("btn-submit-session").addEventListener("click", submitOfficialSessionResult);
document.getElementById("btn-ft-rematch").addEventListener("click", () => launchSelectedMatch());
document.getElementById("btn-ft-hub").addEventListener("click", () => {
  navigateTo(activeOfficialSession ? "season" : "menu");
});

// --- Boot Sequence ---

// Streams the engine download so the title pill shows how far along it is.
async function fetchWasmBytes(onProgress) {
  const resp = await fetch(WASM_URL);
  if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
  const total = Number(resp.headers.get("Content-Length")) || 0;
  if (!resp.body || !total || resp.headers.get("Content-Encoding")) {
    return resp.arrayBuffer();
  }
  const reader = resp.body.getReader();
  const out = new Uint8Array(total);
  let got = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (got + value.length > total) return fetch(WASM_URL).then((r) => r.arrayBuffer());
    out.set(value, got);
    got += value.length;
    onProgress(got / total);
  }
  return out.buffer.slice(0, got);
}

async function bootGame() {
  syncControlSettingsUi();
  updateGamepadBadges();
  const query = new URLSearchParams(window.location.search);
  if (query.get("perf") === "1") {
    const stamp = document.getElementById("build-stamp");
    const paintStamp = () => {
      const fps = engine3d.frameMs > 0 ? Math.round(1000 / engine3d.frameMs) : 0;
      const lines = [BUILD_ID, qualityLabel, fps && `${fps} fps`];
      if (currentScreen === "match") {
        lines.push(`${lateFrames} gaps over 25 ms`, `Longest gap ${Math.round(longestGapMs)} ms`);
      }
      const text = lines.filter(Boolean).join("\n");
      if (stamp.textContent !== text) stamp.textContent = text;
    };
    let qualityLabel = "";
    engine3d.onQualityChange = (level, label) => {
      qualityLabel = level > 0 ? label : "";
      paintStamp();
    };
    stamp.hidden = false;
    paintStamp();
    setInterval(paintStamp, 1000);
  }
  const gfx = query.get("gfx");
  if (gfx === "high" || gfx === "low") engine3d.setQualityMode(gfx);
  else if (engine3d.softwareGL) engine3d.setQualityLevel(QUALITY_LEVELS.length - 1);
  // The frame loop starts at once: menus, pads and the title screen do not wait for anything.
  requestAnimationFrame(mainLoop);
  // Season data is not needed to play a match. It loads alongside the engine and, if the
  // API is slow or down, the game still starts (exhibition matches use the built-in squads).
  refreshWorldOverview().catch((err) => {
    console.warn("season data unavailable:", err);
    const chip = document.getElementById("top-world-chip");
    if (chip) chip.textContent = "SEASON DATA OFFLINE · EXHIBITION READY";
  });

  const titlePill = document.getElementById("title-engine-pill");
  try {
    const bytes = await fetchWasmBytes((frac) => {
      titlePill.textContent = `LOADING MATCH ENGINE… ${Math.round(frac * 100)}%`;
    });
    titlePill.textContent = "STARTING MATCH ENGINE…";
    const { instance } = await WebAssembly.instantiate(bytes, {});
    // Compile the 5v5 open-play paths once during startup. The first
    // snapshot initialization replaces this throwaway session and its log.
    const sim = instance.exports;
    if (sim.sim_init_preset(0, 1, 0, 60, 0, 3)) {
      sim.sim_tick(0, 0, 0, 0, BTN_PASS, 0, 0, 0, 0, 0);
      sim.sim_auto_step(3);
    }
    wasm = sim;
    titlePill.textContent = "3D FLOODLIT STADIUM · 60HZ ENGINE READY";
    await startAttractBackgroundMatch();
  } catch (err) {
    titlePill.textContent = `ENGINE LOAD ERROR: ${err.message}`;
  }
}

window.__psfcDiagnostics = {
  engine3d,
  getWasm: () => wasm,
  getSnapshot: () => currentSnapshot,
  getSubsUsed: () => subsUsedCount,
  getKeysDown: () => [...keysDown],
  stepTicks(count = 180) {
    if (!wasm || !currentSnapshot) return;
    for (let i = 0; i < count; i++) {
      wasm.sim_tick(0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
      const p = readPackedState();
      if (!p) break;
      if (p[3] !== 12) {
        recordReplayFrame(p);
      }
      if (p[17] > 0) drainLiveMatchEvents(p);
      if (p[3] === 12) break;
    }
    resetSimInterpState();
  },
  fastStepToPhase(targetPhase, maxTicks = 28000, requireAttackingHalf = false) {
    if (!wasm || !currentSnapshot) return false;
    const halfLmm = currentSnapshot.format.pitch_length_mm * 0.5;
    for (let i = 0; i < maxTicks; i++) {
      wasm.sim_tick(0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
      const p = readPackedState();
      if (!p) break;
      if (p[17] > 0) drainLiveMatchEvents(p);
      if (p[3] === 12) return false;
      if (p[3] === targetPhase) {
        if (!requireAttackingHalf) {
          resetSimInterpState();
          return true;
        }
        const pps = p[6];
        const ownerSide = p[15];
        const gk0X = p[18 + 4];
        const gk1X = p[18 + pps * 10 + 4];
        const attGoalX = (ownerSide === 0 ? Math.sign(gk1X || 1) : Math.sign(gk0X || -1)) * halfLmm;
        const dist = Math.hypot(attGoalX - p[9], p[10]);
        if (dist < halfLmm * 0.85) {
          // Step 4 ticks so wall defenders & taker settle cleanly on their marks!
          for (let k = 0; k < 4; k++) wasm.sim_tick(0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
          resetSimInterpState();
          return true;
        }
      }
    }
    resetSimInterpState();
    return false;
  },
};

// Control-profile hooks for automated smoke tests / devtools (no gameplay side effects beyond the UI path).
window.__psfcControls = {
  getProfile: () => JSON.parse(JSON.stringify(controlProfile)),
  getQueuedReserved: () => queuedReservedQueue.map((q) => q.slice()),
  setSetting: (key, value) => applyControlSettingChange(key, value),
  rebind: (context, actionKey, phys) => {
    rebindControlProfileAction(context, actionKey, phys);
    syncControlSettingsUi();
  },
  exportJson: () => exportControlProfileJson(),
  importJson: (text) => importControlProfileJson(text),
  glyphFor: (actionKey, context = "attack", family = promptFamilyForSlot(0)) =>
    glyphFor(controlProfile, actionKey, context, family),
  mapKeyboardP1: (isAttacking = true) => mapPhysicalToSimInput(samplePhysicalKeyboardP1(true), controlProfile, isAttacking),
};

bootGame();
