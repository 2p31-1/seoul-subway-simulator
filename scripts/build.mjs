import {build} from 'vite'
import {readFile,writeFile,copyFile} from 'node:fs/promises'
import {resolve} from 'node:path'
import {createHash} from 'node:crypto'

const base=(process.env.BASE_PATH||'/').replace(/\/?$/,'/')
if(!base.startsWith('/')||base.startsWith('//')||new URL(base,'https://localhost').pathname!==base){
  throw Error('BASE_PATH must be an absolute directory path such as /seoul-subway-simulator/')
}
const common={configFile:false,logLevel:'warn',base}
await build({...common,build:{outDir:'dist/client',emptyOutDir:true,rolldownOptions:{input:['index.html','tokyo.html']},chunkSizeWarningLimit:950,target:'es2022'}})
await copyFile('LICENSE','dist/client/licenses/MIT.txt')
await copyFile('ASSETS.md','dist/client/licenses/ASSETS.md')
const shell=await readFile('dist/client/tokyo.html','utf8')
const seoul=await readFile('dist/client/index.html','utf8')
// Files in public/ are copied verbatim. The app ID must include the project
// directory, even for browsers which resolve IDs relative to the origin.
const manifestFile='dist/client/seoul.webmanifest'
const manifest=JSON.parse(await readFile(manifestFile,'utf8'))
manifest.id=manifest.start_url=manifest.scope=base
await writeFile(manifestFile,JSON.stringify(manifest,null,2)+'\n')
const offline=await readFile('worker/seoul-sw.js','utf8')
const revision=createHash('sha256').update(seoul).update(offline)
const shellFiles=['seoul.webmanifest','wasm/rail_core.wasm','data/seoul.json','data/seoul-map.json','data/seoul-campus.json','art/seoul/1.webp',
  'icons/seoul.svg','icons/seoul-192.png','icons/seoul-512.png','icons/seoul-maskable-512.png','icons/apple-touch-icon.png']
for(const file of shellFiles){
  revision.update(await readFile('dist/client/'+file))
}
const entryFiles=Array.from(seoul.matchAll(/(?:href|src)="([^"]+)"/g),match=>match[1])
  .filter(path=>path.startsWith(base+'assets/'))
if(!entryFiles.some(path=>path.endsWith('.js')))throw Error('No Seoul entry point under '+base+'assets/')
const core=[base,...shellFiles.map(file=>base+file),...entryFiles]
await writeFile('dist/client/seoul-sw.js',offline.replace('__REVISION__',revision.digest('hex').slice(0,16))
  .replace('__CORE__',JSON.stringify([...new Set(core)])))
await build({...common,publicDir:false,plugins:[{
  name:'embedded-index',
  resolveId(id){if(id==='virtual:game-index')return '\0game-index'},
  load(id){if(id==='\0game-index')return 'export const koreanShell='+JSON.stringify(seoul)+';export default '+JSON.stringify(shell)}
}],build:{
  outDir:'dist/server',emptyOutDir:true,target:'es2022',minify:true,
  lib:{entry:resolve('worker/index.js'),formats:['es'],fileName:()=> 'index.js'},
  rolldownOptions:{output:{codeSplitting:false}}
}})
const code=await readFile('dist/server/index.js','utf8')
if(code.includes('node:fs')||code.includes('node:zlib')||code.includes('process.env.')||code.includes('__vite-browser-external'))
  throw Error('Server build contains local-only runtime dependencies')
await writeFile('dist/server/wrangler.json',JSON.stringify({name:'tokyo-railways',main:'index.js',
 compatibility_date:'2026-05-01',assets:{directory:'../client',binding:'ASSETS',run_worker_first:['/','/index.html']}}))
console.log('Client and Worker ready. Worker bytes',Buffer.byteLength(code))
