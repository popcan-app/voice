import { readFileSync } from "node:fs"
import { runInThisContext } from "node:vm"
import { parentPort, workerData } from "node:worker_threads"

globalThis.postMessage = (m) => parentPort.postMessage(m)
runInThisContext(readFileSync(workerData, "utf8"), { filename: workerData })
parentPort.on("message", (data) => globalThis.onmessage({ data }))
