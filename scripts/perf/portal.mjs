// 장면 코드가 한 프레임에 하는 일의 양을 주행 순서대로 잰다. 앱과 같은 묶음을 Node에서 실행한다.
//   node --experimental-ffi [--cpu-prof] scripts/perf/portal.mjs 결과.json [계통 역 방향 시작m 끝m km/h]
// 일의 양은 커널이 센 명령어 수(백만, 수거 스레드 포함)다. 다른 작업으로 바쁠 때도 시간보다 덜 흔들린다.
// PACE=0이면 한 번에 만든다.
import * as ffi from 'node:ffi'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'

const [out,route='K1',station='서울역',dir='1',from='0',to='1600',kmh='70']=process.argv.slice(2)
if(!out)throw Error('사용법: node scripts/perf/portal.mjs 결과.json [계통 역 방향 시작m 끝m km/h]')
const file=path.join(fs.mkdtempSync(path.join(os.tmpdir(),'portal-')),'host.js')
await bundle(file)
const box=load(fs.readFileSync(file,'utf8'))
box.pose=JSON.stringify({route,station,dir:+dir,view:'cab',date:'2026-03-20'})
await box.evaluate('host.open(JSON.parse(pose))')
if(box.evaluate('host.error'))throw Error(box.evaluate('host.error'))
box.evaluate('host.take()')
box.evaluate(`host.pace&&(host.pace.ms=${process.env.PACE??4})`)
const start=box.evaluate('host.sim.position'),step=+kmh/3.6/60,frames=[]
box.evaluate(`host.sim.position=${start+ +from};host.sim.phase='driving';host.sim.speed=${+kmh/3.6};host.sim.doors=0;host.frame(0)`)
const {functions}=ffi.dlopen('/usr/lib/libproc.dylib',{proc_pid_rusage:{arguments:['int32','int32','pointer'],return:'int32'}})
const usage=Buffer.alloc(512),at=ffi.getRawPointer(usage)
const cpu=()=>{if(functions.proc_pid_rusage(process.pid,4,at))throw Error('rusage');return Number(usage.readBigUInt64LE(16+29*8))/1e6}
for(let d=+from;d<+to;d+=step){
  const a=cpu()
  box.evaluate(`host.sim.position=${start+d};host.sim.elapsed+=1/60;host.world.render(performance.now())`)
  const b=cpu()
  const bytes=box.evaluate('host.take().byteLength'),c=cpu()
  frames.push([+d.toFixed(1),+(b-a).toFixed(2),+(c-b).toFixed(2),bytes])
  await new Promise(r=>setTimeout(r))
}
const tunnel=d=>box.evaluate(`host.sim.course.tunnel(${start+d})`)
let portal;for(let d=+from;d<+to;d+=2)if(tunnel(d)!==tunnel(d+2)){portal=d;break}
fs.writeFileSync(out,JSON.stringify({route,station,dir,kmh,portal,frames}))
const total=frames.map(f=>f[1]+f[2]).sort((a,b)=>a-b),q=p=>total[Math.floor((total.length-1)*p)].toFixed(1)
console.log(`${route} ${station} 갱구 ${portal} m  프레임 ${total.length}  중앙 ${q(.5)} 95% ${q(.95)} 99% ${q(.99)} 최대 ${q(1)} 백만 명령어  100 초과 ${total.filter(v=>v>100).length}  200 초과 ${total.filter(v=>v>200).length}`)
for(const [d,a,b,n] of frames.filter(f=>f[1]+f[2]>150))console.log(`  ${d} m  장면 ${a}  묶음 ${b}  ${(n/1e6).toFixed(1)} MB`)
