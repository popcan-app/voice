"use strict"
;(() => {
  let program, open, broken
  const text = new TextDecoder()
  const bytes = new TextEncoder()

  const put = (part) => {
    const from = ArrayBuffer.isView(part) ? new Uint8Array(part.buffer, part.byteOffset, part.byteLength) : new Uint8Array(part)
    const at = program.room(from.length)
    new Uint8Array(program.memory.buffer, at, from.length).set(from)
  }

  const run = (name, parts = [], ...more) => {
    parts.forEach(put)
    const size = program[name](...more)
    const said = text.decode(new Uint8Array(program.memory.buffer, program.answer(), size))
    if (said[0] !== "!") return said
    const line = said.indexOf("\n")
    throw Object.assign(new Error(said.slice(line + 1)), { code: said.slice(1, line) })
  }

  const refuse = (code, message) => {
    throw Object.assign(new Error(message), { code })
  }

  const timed = (work) => {
    const from = performance.now()
    const said = work()
    open.spent += performance.now() - from
    return said
  }

  const steps = {
    async load({ program: code, speech, guess = new ArrayBuffer(0), model }) {
      if (program) refuse("input", "a model is loaded already")
      const from = performance.now()
      const { instance } = await WebAssembly.instantiate(code, { env: { clock: () => performance.now() / 1000 } })
      program = instance.exports
      const languages = run("load", [speech, guess, model]).split(",")
      postMessage({ type: "loaded", languages, memory: program.memory.buffer.byteLength, spent: performance.now() - from })
    },
    start({ phrase, language = "", among = [], live = false }) {
      if (!program) refuse("input", "no model is loaded")
      open = { phrase, words: "", spent: 0 }
      run("start", [bytes.encode(language), bytes.encode(among.join(","))], live ? 1 : 0)
    },
    push({ phrase, sound }) {
      if (open?.phrase !== phrase) return
      const words = timed(() => run("push", [sound]))
      if (words === open.words) return
      open.words = words
      postMessage({ type: "words", phrase, text: words })
    },
    end({ phrase }) {
      if (open?.phrase !== phrase) return
      const said = timed(() => run("end"))
      const line = said.indexOf("\n")
      const { spent } = open
      open = undefined
      postMessage({ type: "phrase", phrase, text: said.slice(line + 1), language: said.slice(0, line) || undefined, spent })
    },
    cancel({ phrase }) {
      if (open?.phrase !== phrase) return
      open = undefined
      program.cancel()
    },
  }

  let last = Promise.resolve()
  globalThis.onmessage = ({ data }) => {
    last = last.then(async () => {
      try {
        if (broken) refuse("engine", broken)
        await steps[data.type](data)
      } catch (e) {
        open = undefined
        if (!e.code) broken = String(e)
        postMessage({ type: "failed", phrase: data.phrase, code: e.code ?? "engine", message: e.code ? e.message : broken })
      }
    })
  }
})()
