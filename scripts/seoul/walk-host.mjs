// 웹 장면 전체를 Node에서 실행해 사람을 걷게 한다. Chrome과 서버가 필요 없다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {useChromeMath} from '../port/chrome-math.mjs'
if(process.env.PORT_MATH_WASM)useChromeMath()
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','walk-host-'+process.pid+'.js')
fs.mkdirSync(path.dirname(code),{recursive:true})
// 웹처럼 한 프레임에 만든다.
await bundle(code,{pace:false})
const source=fs.readFileSync(code,'utf8')
fs.unlinkSync(code)
/** `body`는 장면 문맥에서 실행되는 async 함수다. host와 인자 하나를 받는다. */
export async function run(pose,body,input){
  const context=load('')
  if(process.env.PORT_MATH_WASM){
    const math=context.evaluate('Math')
    for(const name of Object.getOwnPropertyNames(Math))if(typeof Math[name]==='function')math[name]=Math[name]
  }
  context.evaluate(source)
  context.input=JSON.stringify({pose,input})
  return JSON.parse(await context.evaluate(`(async()=>{
    const {pose,input}=JSON.parse(globalThis.input??'null')??{}
    await host.open(pose)
    if(host.error)throw Error(host.error)
    const w=host.world,f=w.flight,c=w.course
    let now=performance.now()
    /** 주변이 다 지어질 때까지 그린다. */
    const settle=async()=>{
      for(let i=0,quiet=0;i<900&&quiet<2;i++){
        await new Promise(r=>setTimeout(r,0));host.render(now+=16)
        quiet=!w.flying||w.surrounded()?quiet+1:0
      }
    }
    const press=(seconds,...keys)=>{
      for(let t=0;t<seconds;t+=1/60){w.moveFlight(1/60,k=>keys.includes(k));f.update(w.mode,host.sim.position)}
    }
    const at=()=>({mode:w.mode,feet:[f.position.x,f.person.feet,f.position.z],d:f.distance,up:f.person.feet-c.frame(f.distance).y,grounded:f.person.grounded,sky:f.sky,yaw:f.person.yaw})
    return JSON.stringify(await (${body})({host,w,f,c,settle,press,at,input}))
  })()`))
}
