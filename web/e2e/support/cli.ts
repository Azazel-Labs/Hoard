import { existsSync, statSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', '..')

/** HOARD_CLI, the hoard CLI beside HOARD_BIN, or the newest one built in the usual places. */
export function hoardCli(): string | undefined {
  if (process.env.HOARD_CLI) return process.env.HOARD_CLI
  const exe = process.platform === 'win32' ? 'hoard.exe' : 'hoard'
  const dirs = [...(process.env.HOARD_BIN ? [dirname(resolve(process.env.HOARD_BIN))] : []), ...['target/debug', 'target/agent/debug', 'target/release'].map((d) => join(repo, d))]
  return dirs
    .map((d) => join(d, exe))
    .filter((p) => existsSync(p))
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0]
}
