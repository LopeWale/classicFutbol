// FPL bootstrap-static teams[].code, keyed by catalogue identity. The
// season-specific teams[].id changes when clubs are promoted or relegated.
const fallbackCodes = new Map(Object.entries({
  arsenal: 3, "aston-villa": 7, bournemouth: 91, brentford: 94, brighton: 36,
  chelsea: 8, coventry: 9, "crystal-palace": 31, everton: 11, fulham: 54,
  hull: 88, ipswich: 40, leeds: 2, liverpool: 14, "man-city": 43,
  "man-utd": 1, newcastle: 4, "nottm-forest": 17, tottenham: 6, sunderland: 56,
}));

let codes = new Map(fallbackCodes);
let retryAt = 0;
export async function refreshClubCrests(request, signal, now = Date.now()) {
  if (signal.aborted || now < retryAt) return false;
  retryAt = now + 300000;
  try {
    const response = await request("/api/club-crests", {}, 5000);
    if (!response || signal.aborted) return false;
    const entries = Object.entries(response);
    if (!entries.length || entries.some(([, code]) => !Number.isSafeInteger(code) || code <= 0)) return false;
    codes = new Map([...codes, ...entries]);
    retryAt = now + 86400000;
    return true;
  } catch {
    return false;
  } finally {
    // Leaving the menu is not a provider outage. Retry on the next visit.
    if (signal.aborted) retryAt = 0;
  }
}

function badgeUrl(code, day) {
  return `https://resources.premierleague.com/premierleague/badges/t${code}.png?day=${day}`;
}

// One shared URL per club, even when a full season is in the fixtures list.
// Hidden rows don't need image elements, requests or load handlers.
export function updateCrestStyles(style, now = Date.now()) {
  const day = Math.floor(now / 86400000);
  for (const [id, code] of codes) {
    if (/^[a-z0-9-]+$/.test(id)) style.setProperty("--crest-" + id, `url("${badgeUrl(code, day)}")`);
  }
}

export function addClubCrest(label, id) {
  if (!id || !/^[a-z0-9-]+$/.test(id)) return;
  label.classList.add("club-label");
  label.style.setProperty("--club-image", `var(--crest-${id}, none)`);
}

// Keep assets out of builds and frozen fixture snapshots. On the next
// menu visit each UTC day, request fresh artwork even for unchanged URLs.
export function renderClubCrest(slot, clubId, initials, now = Date.now()) {
  const code = codes.get(clubId);
  const day = Math.floor(now / 86400000);
  const key = clubId + ":" + code + ":" + day;
  const retryAt = Number(slot.dataset.retryAt || Infinity);
  if (slot.dataset.crest === key && now < retryAt) return;
  delete slot.dataset.retryAt;
  slot.dataset.crest = key;
  slot.textContent = initials;
  if (!code) return;

  const image = new Image();
  image.alt = "";
  image.referrerPolicy = "no-referrer";
  image.decoding = "async";
  image.onload = () => {
    // Club selection can change while the previous image is in flight.
    if (slot.dataset.crest === key) slot.replaceChildren(image);
  };
  image.onerror = () => {
    if (slot.dataset.crest === key) slot.dataset.retryAt = String(Date.now() + 60000);
  };
  image.src = badgeUrl(code, day);
}
