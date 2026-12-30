import { trial } from "./talk.mjs"

const get = async (name) => (await fetch(`/${name}`)).arrayBuffer()

globalThis.heard = async (script, names, clip, language, times) => {
  const worker = new Worker(script)
  try {
    const files = Object.fromEntries(await Promise.all(Object.entries(names).map(async ([k, name]) => [k, await get(name)])))
    return await trial(worker, files, new Int16Array(await get(clip)), language, times)
  } finally {
    worker.terminate()
  }
}
