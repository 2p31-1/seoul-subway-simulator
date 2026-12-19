// 장면 호스트를 파일 하나로 묶는다. node build.mjs <출력.js> [--app] [--minify]
// --live는 여기에 네이티브 문서와 화면(js/ui)을 더한다.
// --app은 웹 시작 화면과 운행(js/game)까지 함께 묶는다.
import {rolldown} from 'rolldown'
import {fileURLToPath} from 'node:url'
import {resolve} from 'node:path'
import {define,nativePage} from '../game/plugin.mjs'
const here=fileURLToPath(new URL('.',import.meta.url))
/** world.ts의 WebGL 렌더러를 묶음 기록기로 바꾸고, network.ts의 departure가 받은 인자를 남긴다. iOS의 페이지 빌드도 쓴다. */
export function sceneRenderer(){
  const swap=[['new T.WebGLRenderer(','new HostRenderer('],['new T.PMREMGenerator(','new HostPMREM(']]
  return {
    name:'seoul-host',
    resolveId(id){if(id==='three/addons/loaders/HDRLoader.js')return here+'hdr.js'},
    transform(code,id){
      if(id.endsWith('/src/seoul/network.ts')){
        const from='export function departure('
        if(code.split(from).length!==2)throw Error('network.ts에서 '+from+' 를 찾지 못함')
        return `import {trips} from ${JSON.stringify(here+'trip.js')}\n`+code.replace(from,'function makeDeparture(')+`
export function departure(db:Database,key:string,index:number,dir:Dir,booking?:Booking,vehicle?:string):{plan:Journey,tracks:Tracks}{
  const made=makeDeparture(db,key,index,dir,booking,vehicle)
  trips.set(made.plan,{key,index,dir,vehicle:vehicle??null,booking:booking?{day:booking.day,run:booking.runs.indexOf(booking.run),at:booking.at}:null})
  return made
}
`
      }
      if(!id.endsWith('/src/scene/world.ts'))return
      for(const [from,to] of swap){
        if(!code.includes(from))throw Error('world.ts에서 '+from+' 를 찾지 못함')
        code=code.replaceAll(from,to)
      }
      return `import {HostRenderer,HostPMREM} from ${JSON.stringify(here+'renderer.js')}\n`+code
    }
  }
}
export async function bundle(file,{minify=false,app=false,live=false}={}){
  const build=await rolldown({
    input:here+(live?'../game/live.js':app?'app.js':'entry.js'),platform:'browser',logLevel:'warn',
    ...(app||live)&&{transform:{define}},
    onLog(level,log,next){if(log.code!=='EVAL')next(level,log)},
    plugins:[...app||live?[nativePage({live})]:[],{
      name:'no-css',
      resolveId(id){if(id.endsWith('.css'))return {id:'\0css',moduleSideEffects:false}},
      load(id){if(id==='\0css')return {code:'',moduleType:'js'}}
    },sceneRenderer()]
  })
  await build.write({file,format:'iife',name:'SeoulHost',codeSplitting:false,strictExecutionOrder:true,minify})
  await build.close()
}
if(process.argv[1]===fileURLToPath(import.meta.url))await bundle(resolve(process.argv[2]??'host.js'),{minify:process.argv.includes('--minify'),app:process.argv.includes('--app'),live:process.argv.includes('--live')})
