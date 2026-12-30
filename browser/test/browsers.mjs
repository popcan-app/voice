import { createReadStream, existsSync, readFileSync } from "node:fs"
import { createServer } from "node:http"
import { availableParallelism } from "node:os"
import { join } from "node:path"
import { pathToFileURL } from "node:url"
import { clips, file, inTurn, root } from "./files.mjs"

const [built, models, core] = process.argv.slice(2)
const { chromium, webkit } = (await import(pathToFileURL(core).href)).default
const times = Number(process.env.TIMES || 1)
const list = JSON.parse(readFileSync(join(built, "browser.json"), "utf8"))
const some = clips(built, models)
const kinds = { js: "text/javascript", mjs: "text/javascript", wasm: "application/wasm", html: "text/html" }
const policy = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'"

const server = createServer((ask, answer) => {
  const [, where, name] = ask.url.split("/")
  const path = { page: join(root, "browser/test/page.html"), test: join(root, "browser/test", name ?? ""), files: join(built, name ?? ""), models: join(models, name ?? "") }[where]
  if (!path || !existsSync(path)) return answer.writeHead(404).end()
  answer.writeHead(200, { "content-type": kinds[path.split(".").at(-1)] ?? "application/octet-stream", "content-security-policy": policy })
  createReadStream(path).pipe(answer)
})
await new Promise((r) => server.listen(0, "127.0.0.1", r))
const home = `http://localhost:${server.address().port}`

const middle = (v) => v.sort((a, b) => a - b)[v.length >> 1]
let wrong = 0

for (const kind of [chromium, webkit]) {
  const browser = await kind.launch()
  for (const program of list.programs) {
    const page = await browser.newPage()
    await page.goto(`${home}/page`)
    const can = await page.evaluate((probe) => WebAssembly.validate(Uint8Array.from(atob(probe), (c) => c.charCodeAt(0))), program.probe)
    await page.close()
    if (!can) {
      console.log(`${kind.name()} ${browser.version()} ${program.file}: this browser does not know its instructions`)
      if (program === list.programs.at(-1)) wrong++
      continue
    }
    const all = []
    const from = performance.now()
    await inTurn(some, Math.max(1, Math.min(4, availableParallelism() - 1)), async (c) => {
      const page = await browser.newPage()
      try {
        await page.goto(`${home}/page`)
        const names = { program: `files/${program.file}`, speech: `models/${file("silero_vad")}`, guess: `models/${file("tinylid")}`, model: `models/${file(c.model)}` }
        const got = await page.evaluate(([...a]) => globalThis.heard(...a), [`/files/${list.worker.file}`, names, `files/${c.file}`, c.language, times])
        all.push({ model: c.model, ...got })
        if (got.text !== c.text) throw new Error(`${got.text} instead of ${c.text}`)
      } catch (e) {
        wrong++
        console.log(`${kind.name()} ${program.file} ${c.model}: ${e.message}`)
      } finally {
        await page.close()
      }
    })
    const show = (k) => `${middle(all.map((a) => a[k]))} (${Math.min(...all.map((a) => a[k]))} to ${Math.max(...all.map((a) => a[k]))})`
    console.log(`${kind.name()} ${browser.version()} ${program.file}: ${all.length} clips in ${Math.round((performance.now() - from) / 1000)} s, load ${show("load")} ms, ${show("rate")} ms a second of sound, memory ${show("memory")}`)
    if (process.env.EACH) for (const a of all) console.log(`  ${a.model} ${a.load} ${a.rate} ${a.memory}`)
  }
  await browser.close()
}
server.close()
if (wrong) process.exit(1)
