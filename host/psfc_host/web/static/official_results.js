// Hold only an unfinished official submission. The server still replays the
// frozen fixture and owns the accepted score, even after a lost response.
const pending = new Map();
const sending = new Map();

async function storeOperation(operation) {
  const db = await new Promise((resolve, reject) => {
    const request = indexedDB.open("psfc-official-results", 1);
    request.onupgradeneeded = () => request.result.createObjectStore("pending", { keyPath: "id" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction("pending", "readwrite");
      const request = operation(tx.objectStore("pending"));
      tx.oncomplete = () => resolve(request.result);
      tx.onabort = () => reject(tx.error);
    });
  } finally {
    db.close();
  }
}

export function submitResult(entry, save = true) {
  if (sending.has(entry.id)) return sending.get(entry.id);
  const task = send(entry, save).finally(() => sending.delete(entry.id));
  sending.set(entry.id, task);
  return task;
}

async function send(entry, save) {
  const { id, sessionId, fixtureId, body } = entry;
  pending.set(id, entry);
  if (save) {
    // Storage may be disabled. Still attempt the save and keep an in-memory
    // copy for the next menu visit while this tab stays open.
    await storeOperation(store => store.put(entry)).catch(() => {});
  }
  const url = `/api/sessions/${encodeURIComponent(sessionId)}/complete`;
  for (let attempt = 0; ; attempt++) {
    const controller = new AbortController();
    const deadline = setTimeout(() => controller.abort(), 60000);
    let response, data;
    try {
      response = await fetch(url, {
        method: "POST", headers: { "Content-Type": "application/json" },
        body, signal: controller.signal,
      });
      data = await response.json();
    } finally {
      clearTimeout(deadline);
    }
    if (response.status === 409 && data.code === "world_revision_conflict") {
      if (!attempt) continue;
      throw new Error("Season busy");
    }
    const result = data.accepted_result;
    const rejected = [404, 409, 422].includes(response.status) && data.detail != null;
    // A partial success reply can arrive after the host committed. Retry the
    // same log for confirmation. An admin ruling has no session or replay.
    const ruled = data.idempotent_duplicate === true && result?.source === "admin" &&
      result.world_id === entry.world && result.fixture_id === fixtureId;
    const complete = [result?.world_id, result?.fixture_id, result?.session_id, result?.final_hash_hex]
      .every(value => typeof value === "string" && value.trim());
    if (!rejected && (!response.ok || (!ruled && !complete))) throw new Error("Save unavailable");
    pending.delete(id);
    await storeOperation(store => store.delete(id)).catch(() => {});
    // A duplicate request can return an existing or corrected result for
    // the fixture. Never describe a different match as our successful save.
    if (rejected || ruled || result.world_id !== entry.world || result.fixture_id !== fixtureId || result.session_id !== sessionId ||
        result.final_hash_hex !== entry.hash) return null;
    return result;
  }
}

export async function retryResults(world, active) {
  const saved = await storeOperation(store => store.getAll()).catch(() => []);
  const entries = new Map(saved.map(entry => [entry.id, entry]));
  for (const [id, entry] of pending) entries.set(id, entry);
  let changed = false;
  for (const entry of entries.values()) {
    if (!active()) break;
    if (entry.world !== world) continue;
    try {
      await submitResult(entry, false);
      changed = true;
    } catch {
      // Wait for the next connection or menu visit.
    }
  }
  return changed;
}
