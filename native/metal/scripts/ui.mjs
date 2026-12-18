// Bundle the web interface for the native application. The scene and the
// audio graph are replaced by the thin modules in js/ui.
import {rolldown} from 'rolldown'
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const here=dirname(fileURLToPath(import.meta.url))
const root=resolve(here,'../../..')
const swap={[join(root,'src/scene/world.ts')]:join(here,'../js/ui/world.ts'),[join(root,'src/audio.ts')]:join(here,'../js/ui/audio.ts')}

/** One classic script. Style sheets register themselves in the order in
 * which their modules run, the order of the cascade in the web build. */
export async function bundleUi(){
  const inputs=new Set()
  const bundle=await rolldown({
    input:join(here,'../js/ui/main.ts'),
    cwd:root,
    logLevel:'silent',
    transform:{define:{'import.meta.env.BASE_URL':'"/"','import.meta.env.PROD':'false'}},
    plugins:[{
      name:'native-interface',
      async resolveId(id,importer){
        if(id.startsWith('@fontsource'))return {id:'\0empty'}
        const found=await this.resolve(id,importer,{skipSelf:true})
        return found&&swap[found.id]?swap[found.id]:found
      },
      load(id){
        if(id==='\0empty')return ''
        if(id.startsWith(root+'/src/')||id.includes('/js/ui/'))inputs.add(id)
        if(!id.endsWith('.css'))return
        const css=readFileSync(id,'utf8').replace(/@import\s+"([^"]+)";/g,(_,file)=>{
          const path=resolve(dirname(id),file)
          inputs.add(path)
          return readFileSync(path,'utf8')
        })
        return {code:`globalThis.__metalStyle(${JSON.stringify(css)},${JSON.stringify(id.slice(root.length+1))})`,moduleType:'js'}
      },
      transform(code,id){
        if(!id.endsWith('src/game.ts'))return
        const marked=code.replace(/^(\s*begin\(\)\s*\{)/m,'$1globalThis.__metalGame=this;')
        if(marked===code)throw Error('Game.begin() not found')
        return marked
      }
    }]
  })
  const {output}=await bundle.generate({format:'iife',codeSplitting:false,minify:process.env.UI_READABLE?false:true})
  await bundle.close()
  return {code:output[0].code,inputs:[...inputs].sort()}
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  const out=process.argv[2]
  mkdirSync(out,{recursive:true})
  const {code,inputs}=await bundleUi()
  writeFileSync(join(out,'ui.js'),code)
  writeFileSync(join(out,'ui.inputs'),inputs.join('\n'))
  const fonts=join(root,'node_modules')
  for(const set of ['latin','latin-ext'])
    copyFileSync(join(fonts,`@fontsource-variable/inter/files/inter-${set}-wght-normal.woff2`),join(out,`inter-${set}.woff2`))
  copyFileSync(join(fonts,'@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal.woff2'),join(out,'barlow-condensed.woff2'))
}
