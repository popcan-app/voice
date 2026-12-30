export function talk(worker) {
  const told = []
  let wake = () => {}
  worker.onmessage = ({ data }) => {
    told.push(data)
    wake()
  }
  worker.onerror = (e) => {
    told.push({ type: "failed", code: "worker", message: e.message })
    wake()
  }
  const until = async (...types) => {
    for (;;) {
      const i = told.findIndex((m) => types.includes(m.type))
      if (i >= 0) return told.splice(0, i + 1).at(-1)
      await new Promise((r) => (wake = r))
    }
  }
  const send = (m) => worker.postMessage(m)
  return {
    send,
    until,
    load: (files) => {
      send({ type: "load", ...files })
      return until("loaded", "failed")
    },
    say: (phrase, sound, how = {}) => {
      send({ type: "start", phrase, ...how })
      for (let i = 0; i < sound.length; i += 1600) send({ type: "push", phrase, sound: sound.slice(i, i + 1600) })
      send({ type: "end", phrase })
      return until("phrase", "failed")
    },
  }
}

export async function trial(worker, files, sound, language, times = 3) {
  const t = talk(worker)
  const loaded = await t.load(files)
  if (loaded.type === "failed") throw new Error(loaded.message)
  const spent = []
  let text
  for (let i = 0; i < times; i++) {
    const said = await t.say(i, sound, { language })
    if (said.type === "failed") throw new Error(said.message)
    text ??= said.text
    if (said.text !== text) throw new Error(`the second time it heard ${said.text}`)
    if (i || times === 1) spent.push(said.spent)
  }
  return { text, load: Math.round(loaded.spent), memory: loaded.memory, rate: Math.round(Math.min(...spent) / (sound.length / 16000)) }
}
