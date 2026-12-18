// 장면 호스트를 파일 하나로 묶는다. node build.mjs <출력.js> [--app] [--minify]
// --app은 웹 시작 화면과 운행(js/game)까지 함께 묶는다.
import {rolldown} from 'rolldown'
import {fileURLToPath} from 'node:url'
import {resolve} from 'node:path'
import {define,nativePage} from '../game/plugin.mjs'
const here=fileURLToPath(new URL('.',import.meta.url))
export async function bundle(file,{minify=false,app=false}={}){
  const swap=[['new T.WebGLRenderer(','new HostRenderer('],['new T.PMREMGenerator(','new HostPMREM(']]
  const build=await rolldown({
    input:here+(app?'app.js':'entry.js'),platform:'browser',logLevel:'warn',
    ...app&&{transform:{define}},
    onLog(level,log,next){if(log.code!=='EVAL')next(level,log)},
    plugins:[...app?[nativePage()]:[],{
      name:'seoul-host',
      resolveId(id){
        if(id==='three/addons/loaders/HDRLoader.js')return here+'hdr.js'
        if(id.endsWith('.css'))return {id:'\0css',moduleSideEffects:false}
      },
      load(id){if(id==='\0css')return {code:'',moduleType:'js'}},
      transform(code,id){
        if(!id.endsWith('/src/scene/world.ts'))return
        for(const [from,to] of swap){
          if(!code.includes(from))throw Error('world.ts에서 '+from+' 를 찾지 못함')
          code=code.replaceAll(from,to)
        }
        return `import {HostRenderer,HostPMREM} from ${JSON.stringify(here+'renderer.js')}\n`+code
      }
    }]
  })
  await build.write({file,format:'iife',name:'SeoulHost',codeSplitting:false,strictExecutionOrder:true,minify})
  await build.close()
}
if(process.argv[1]===fileURLToPath(import.meta.url))await bundle(resolve(process.argv[2]??'host.js'),{minify:process.argv.includes('--minify'),app:process.argv.includes('--app')})
