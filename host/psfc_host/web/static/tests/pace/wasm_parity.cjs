// Pass a known-good WASM build with the same
// input and render contract, e.g. node wasm_parity.cjs /path/to/previous.wasm
// Append --frozen to replay the reference fixture on a newer gameplay version.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

function instantiate(file) {
  const module = new WebAssembly.Module(fs.readFileSync(file));
  return new WebAssembly.Instance(module, {}).exports;
}

assert.ok(process.argv[2], "Supply the reference WASM build");
const reference = instantiate(process.argv[2]);
const candidate = instantiate(path.resolve(__dirname, "../../wasm/psfc_wasm.wasm"));

// Include conflicting commands, short releases and changes of direction
// during a charge. Button masks match psfc-sim/src/input.rs.
const commands = [
  1, 16 | 1, 2 | 512, 4 | 2048, 8 | 2048, 8 | 512, 512 | 2048 | 8,
  32 | 16, 64 | 16, 128, 256, 4096 | 8192, 16384, 1024, 32768 | 16, 1 | 8, 1 | 2 | 4 | 8,
];

function advance(sim, t) {
  const action = Math.floor(t / 37);
  const buttons = t % 37 < action % 15 + 1 ? commands[action % commands.length] : 0;
  const mx = t % 100 < 50 ? 127 : -127, my = t % 160 < 80 ? 80 : -80;
  const aim = t % 16 < 8 ? 127 : -127;
  assert.equal(sim.sim_tick(mx, my, aim, 0, buttons, 0, 0, 0, 0, 0), t + 1);
  sim.sim_pack_render_state();
  return new Int32Array(sim.memory.buffer, sim.wasm_packed_state_ptr(), sim.wasm_packed_state_len());
}

function log(sim) {
  sim.sim_export_input_log_json();
  return JSON.parse(new TextDecoder().decode(
    new Uint8Array(sim.memory.buffer, sim.wasm_output_ptr(), sim.wasm_output_len())
  ));
}

for (const [format, name] of ["5v5", "11v11"].entries()) {
  assert.equal(reference.sim_init_preset(format, 22, 0, 5400, 0, 3), 1);
  if (process.argv.includes("--frozen")) {
    const snapshot = new Uint8Array(reference.memory.buffer,
      reference.wasm_output_ptr(), reference.wasm_output_len());
    const ptr = candidate.wasm_prepare_input_buf(snapshot.length);
    new Uint8Array(candidate.memory.buffer, ptr, snapshot.length).set(snapshot);
    assert.equal(candidate.sim_init_from_snapshot_json(), 1);
  } else {
    assert.equal(candidate.sim_init_preset(format, 22, 0, 5400, 0, 3), 1);
  }
  let played = false;
  for (let t = 0; t < 2400; t++) {
    const expected = advance(reference, t);
    played ||= expected[3] === 1;
    assert.deepEqual(advance(candidate, t), expected, name + " diverged at tick " + (t + 1));
  }
  assert.ok(played, name + " never left kickoff");
  assert.deepEqual(log(candidate), log(reference), name + " inputs or state hashes diverged");
  console.log(name + " matched for 2400 ticks, including render cues and replay checkpoints");
}
