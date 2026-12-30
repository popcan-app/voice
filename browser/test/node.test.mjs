import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import { readFileSync } from "node:fs"
import { availableParallelism } from "node:os"
import { join } from "node:path"
import { test } from "node:test"
import { Worker } from "node:worker_threads"
import { clips, file, inTurn } from "./files.mjs"
import { talk, trial } from "./talk.mjs"

const built = process.env.BROWSER_FILES
const models = process.env.VOICE_MODELS
const skip = models ? false : "VOICE_MODELS is not set"
const list = JSON.parse(readFileSync(join(built, "browser.json"), "utf8"))
const bytes = (...p) => {
  const b = readFileSync(join(...p))
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.length)
}

async function heard(work) {
  const thread = new Worker(new URL("worker.mjs", import.meta.url), { workerData: join(built, list.worker.file) })
  const worker = { postMessage: (m) => thread.postMessage(m) }
  thread.on("message", (data) => worker.onmessage({ data }))
  thread.on("error", (e) => worker.onerror(e))
  try {
    return await work(worker)
  } finally {
    await thread.terminate()
  }
}

const files = (program, model) => ({
  program: bytes(built, program.file),
  speech: bytes(models, file("silero_vad")),
  guess: bytes(models, file("tinylid")),
  model: bytes(models, file(model)),
})
const sound = (name) => new Int16Array(bytes(built, name))

test("the list names the files as they are and the plain program last", () => {
  for (const f of [list.worker, ...list.programs, ...list.clips]) {
    const b = readFileSync(join(built, f.file))
    assert.equal(b.length, f.bytes)
    assert.equal(createHash("sha256").update(b).digest("hex"), f.sha256)
  }
  for (const p of list.programs) assert.ok(WebAssembly.validate(Buffer.from(p.probe, "base64")), p.file)
  assert.deepEqual(list.programs.map((p) => p.file), ["hear-relaxed.wasm", "hear-simd.wasm"])
})

test("the programs ask the page for a clock and nothing else", () => {
  for (const p of list.programs) {
    const needs = WebAssembly.Module.imports(new WebAssembly.Module(readFileSync(join(built, p.file))))
    assert.deepEqual(needs, [{ module: "env", name: "clock", kind: "function" }])
  }
})

for (const program of list.programs) {
  test(`${program.file} writes what the native program writes`, { skip }, async (t) => {
    const some = clips(built, models)
    assert.ok(some.length)
    const wrong = []
    await inTurn(some, Math.min(4, availableParallelism()), async (c) => {
      const got = await heard((w) => trial(w, files(program, c.model), sound(c.file), c.language))
      t.diagnostic(`${c.model}: load ${got.load} ms, ${got.rate} ms a second, ${(got.memory / 1048576).toFixed(1)} MiB`)
      if (got.text !== c.text) wrong.push({ model: c.model, native: c.text, browser: got.text })
    })
    assert.deepEqual(wrong, [])
    t.diagnostic(`${some.length} of the ${list.clips.length} clips, those whose model is in VOICE_MODELS`)
  })
}

test("a phrase from start to end, cancelled, refused and live", { skip }, () =>
  heard(async (w) => {
    const clip = list.clips.find((c) => c.model === "en-ru-uk")
    const x = sound(clip.file)
    const { send, load, say, until } = talk(w)
    send({ type: "start", phrase: 1 })
    assert.equal((await until("failed")).code, "input")
    const loaded = await load(files(list.programs[1], clip.model))
    assert.deepEqual(loaded.languages, ["en", "ru", "uk"])

    const guessed = await say(2, x, { among: ["en", "ru", "xx"] })
    assert.deepEqual([guessed.phrase, guessed.text, guessed.language], [2, clip.text, "ru"])
    assert.ok(guessed.spent > 0)

    const nothing = await say(3, new Int16Array(16000 * 3))
    assert.deepEqual([nothing.text, nothing.language], ["", undefined])

    send({ type: "start", phrase: 4, language: "ru" })
    send({ type: "push", phrase: 4, sound: x })
    send({ type: "cancel", phrase: 4 })
    send({ type: "end", phrase: 4 })
    const after = await say(5, x, { language: "ru" })
    assert.deepEqual([after.phrase, after.text], [5, clip.text])

    for (const how of [{ language: "de" }, { among: ["de"] }]) {
      const refused = await say(6, x, how)
      assert.deepEqual([refused.type, refused.phrase, refused.code], ["failed", 6, "language"])
    }
    const long = await say(7, new Int16Array(16000 * 121), { language: "ru" })
    assert.deepEqual([long.type, long.code], ["failed", "limit"])

    for (const how of [{ language: "ru" }, {}]) {
      send({ type: "start", phrase: 8, live: true, ...how })
      for (let i = 0; i < x.length; i += 1600) send({ type: "push", phrase: 8, sound: x.slice(i, i + 1600) })
      assert.ok((await until("words", "failed")).text)
      send({ type: "end", phrase: 8 })
      const live = await until("phrase", "failed")
      assert.deepEqual([live.text, live.language], [clip.text, "ru"])
    }
    assert.equal((await load(files(list.programs[1], clip.model))).code, "input")
  }))

test("a broken model or program is told and nothing hangs", { skip }, async () => {
  const good = files(list.programs[1], "en-ru-uk")
  const cut = await heard((w) => talk(w).load({ ...good, model: good.model.slice(0, 1 << 20) }))
  assert.deepEqual([cut.type, cut.code], ["failed", "model"])
  await heard(async (w) => {
    const t = talk(w)
    assert.equal((await t.load({ ...good, program: new ArrayBuffer(8) })).code, "engine")
    assert.equal((await t.say(1, new Int16Array(1600))).code, "engine")
  })
})
