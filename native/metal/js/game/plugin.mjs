// Bundler rules which let the web page run in the native application.
// Shared by the game bundle here and by the scene host's bundle.
import {readFileSync} from 'node:fs'
import {dirname,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const here=name=>fileURLToPath(new URL(name,import.meta.url))
const web=fileURLToPath(new URL('../../../../src/',import.meta.url))
// [importing web module, request, native module]
const swaps=[
  ['seoul/main.ts','../game.ts','game.js'],
  ['game.ts','./scene/world.ts','world.js']
]
/** With `live`, the document, styles and canvases are native (js/ui). */
export function nativePage({live=false}={}){
  return {
    name:'native-page',
    resolveId(source,importer){
      // Fonts come from the application bundle.
      if(source.startsWith('@fontsource'))return '\0empty'
      if(live&&source==='./dom.js'&&importer?.startsWith(here('./')))return here('../ui/dom.js')
      // Resolved here, before other plugins drop style sheets.
      if(importer&&source.endsWith('.css'))return resolve(dirname(importer),source)
      const rule=importer&&swaps.find(([from,request])=>importer===web+from&&source===request)
      if(rule)return here(rule[2])
    },
    // Style sheets register in module order, the cascade of the web build.
    load(id){
      if(id==='\0empty')return 'export {}'
      if(!id.endsWith('.css'))return
      const read=file=>{
        this.addWatchFile(file)
        return readFileSync(file,'utf8').replace(/@import\s+"([^"]+)";/g,(_,name)=>read(resolve(dirname(file),name)))
      }
      const name=id.slice(resolve(web,'..').length+1)
      return {code:`globalThis.__metalStyle?.(${JSON.stringify(read(id))},${JSON.stringify(name)})`,moduleType:'js'}
    }
  }
}
// Not '/': the page at the site root links to the Tokyo simulator.
export const define={'import.meta.env.BASE_URL':'"./"','import.meta.env.PROD':'false'}
