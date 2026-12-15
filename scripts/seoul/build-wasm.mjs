// rustup target add wasm32-unknown-unknown
import {execFileSync} from 'node:child_process'
import {copyFileSync,mkdirSync} from 'node:fs'
import {resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const root=fileURLToPath(new URL('../../',import.meta.url))
const dir=resolve(root,'native/core')
const target='wasm32-unknown-unknown'
const destination=resolve(root,'public/wasm')
execFileSync('cargo',['build','--release','--locked','--target',target,'--target-dir','target'],{cwd:dir,stdio:'inherit'})
mkdirSync(destination,{recursive:true})
copyFileSync(resolve(dir,'target',target,'release/rail_core.wasm'),resolve(destination,'rail_core.wasm'))
