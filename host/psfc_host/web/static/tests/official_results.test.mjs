// No IndexedDB in Node. Exercise the in-memory fallback when storage is blocked.
import { test } from "node:test";
import assert from "node:assert/strict";
import { retryResults, submitResult } from "../official_results.js";

const entry = {
  id: "session:123", sessionId: "session", fixtureId: "match", world: "season",
  hash: "123", body: JSON.stringify({claimed_final_hash_hex: "123"}),
};
const result = {session_id: "session", fixture_id: "match", world_id: "season", final_hash_hex: "123"};
const active = () => true;
function replies(t, ...responses) {
  return t.mock.method(globalThis, "fetch", async (url, request) => {
    assert.equal(url, "/api/sessions/session/complete");
    assert.equal(request.body, entry.body);
    const [status, data] = responses.shift();
    return Response.json(data, { status });
  }).mock;
}

test("transient failures cannot lose a save, duplicate it or move it between seasons", async t => {
  const calls = replies(t, [503, {}], [200, {accepted_result: result}]);
  const first = submitResult(entry);
  assert.equal(first, submitResult(entry));
  await assert.rejects(first);
  assert.equal(await retryResults("other", active), false);
  assert.equal(await retryResults("season", () => false), false);
  assert.equal(calls.callCount(), 1);
  assert.equal(await retryResults("season", active), true);
  assert.equal(await retryResults("season", active), false);
  assert.equal(calls.callCount(), 2);
});

test("two conflicting writes defer the save until a later visit", async t => {
  const conflict = [409, {code: "world_revision_conflict"}];
  const calls = replies(t, conflict, conflict, [200, {accepted_result: result}]);
  await assert.rejects(submitResult(entry));
  assert.equal(calls.callCount(), 2);
  assert.equal(await retryResults("season", active), true);
  assert.equal(calls.callCount(), 3);
});

test("an invalid replay cannot be resubmitted automatically", async t => {
  const calls = replies(t, [422, {detail: "State hash mismatch"}]);
  assert.equal(await submitResult(entry), null);
  assert.equal(await retryResults("season", active), false);
  assert.equal(calls.callCount(), 1);
});

test("an accepted result with a different identity cannot confirm this save", async t => {
  const changed = Object.keys(result).map(field => [200, {
    idempotent_duplicate: true, accepted_result: {...result, [field]: "other"},
  }]);
  const calls = replies(t, ...changed);
  for (const _ of changed) assert.equal(await submitResult(entry), null);
  assert.equal(await retryResults("season", active), false);
  assert.equal(calls.callCount(), changed.length);
});

test("incomplete success responses cannot erase the only pending submission", async t => {
  const partial = [{}, "ok", ...Object.keys(result).map(field => ({ ...result, [field]: null }))];
  const calls = replies(t, ...partial.map(accepted_result => [200, {accepted_result}]),
    [200, {accepted_result: result}]);
  await assert.rejects(submitResult(entry));
  for (let i = 1; i < partial.length; i++) assert.equal(await retryResults("season", active), false);
  assert.equal(await retryResults("season", active), true);
  assert.equal(calls.callCount(), partial.length + 1);
  assert.equal(await retryResults("season", active), false);
});

test("an admin ruling ends retries without claiming the match was saved", async t => {
  const calls = replies(t, [200, {idempotent_duplicate: true, accepted_result: {
    ...result, source: "admin", session_id: null, final_hash_hex: null,
  }}]);
  assert.equal(await submitResult(entry), null);
  assert.equal(await retryResults("season", active), false);
  assert.equal(calls.callCount(), 1);
});
