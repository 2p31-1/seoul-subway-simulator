// Bundler rules which let the web page run in the native application.
// Shared by the game bundle here and by the scene host's bundle.
import {fileURLToPath} from 'node:url'

const here=name=>fileURLToPath(new URL(name,import.meta.url))
const web=fileURLToPath(new URL('../../../../src/',import.meta.url))
// [importing web module, request, native module]
const swaps=[
  ['seoul/main.ts','../game.ts','game.js'],
  ['game.ts','./scene/world.ts','world.js']
]
export function nativePage(){
  return {
    name:'native-page',
    resolveId(source,importer){
      if(/\.css$/.test(source)||source.startsWith('@fontsource'))return '\0empty'
      const rule=importer&&swaps.find(([from,request])=>importer===web+from&&source===request)
      if(rule)return here(rule[2])
    },
    load(id){if(id==='\0empty')return 'export {}'}
  }
}
// Not '/': the page at the site root links to the Tokyo simulator.
export const define={'import.meta.env.BASE_URL':'"./"','import.meta.env.PROD':'false'}
