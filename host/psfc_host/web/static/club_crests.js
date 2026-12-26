// FPL bootstrap-static teams[].code, keyed by catalogue identity. The
// season-specific teams[].id changes when clubs are promoted or relegated.
const codes = new Map(Object.entries({
  arsenal: 3, "aston-villa": 7, bournemouth: 91, brentford: 94, brighton: 36,
  chelsea: 8, coventry: 9, "crystal-palace": 31, everton: 11, fulham: 54,
  hull: 88, ipswich: 40, leeds: 2, liverpool: 14, "man-city": 43,
  "man-utd": 1, newcastle: 4, "nottm-forest": 17, tottenham: 6, sunderland: 56,
}));

// Keep assets out of builds and frozen fixture snapshots. On the next
// menu visit each UTC day, request fresh artwork even for unchanged URLs.
export function renderClubCrest(slot, clubId, initials, now = Date.now()) {
  const code = codes.get(clubId);
  const day = Math.floor(now / 86400000);
  const key = clubId + ":" + day;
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
  image.src = `https://resources.premierleague.com/premierleague/badges/t${code}.png?day=${day}`;
}
