import { existsSync, readFileSync } from "node:fs"
import { join } from "node:path"

export const root = new URL("../../", import.meta.url).pathname
const list = JSON.parse(readFileSync(join(root, "models/recognize.json"), "utf8")).files

export const file = (name) => list.find((f) => f.name === name).file

export function clips(built, models) {
  return JSON.parse(readFileSync(join(built, "browser.json"), "utf8")).clips.filter((c) => existsSync(join(models, file(c.model))))
}

export async function inTurn(some, at, work) {
  const left = [...some]
  await Promise.all(
    Array.from({ length: at }, async () => {
      for (let one; (one = left.shift()); ) await work(one)
    }),
  )
}
