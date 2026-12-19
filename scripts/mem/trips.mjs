// 노선을 바꾼 뒤 앞 장면이 수거되는지 Node에서 확인한다. 앱과 같은 운행·장면 묶음을 실행한다.
//   node --expose-gc --max-old-space-size=12000 scripts/mem/trips.mjs [K3:335 K7:729 ...] [--why]
// 남은 장면이 있으면 실패한다. --why는 힙 스냅숏을 찍어 무엇이 붙잡는지 뿌리에서부터 보여 준다.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {writeHeapSnapshot} from 'node:v8'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {retainers} from './retainers.mjs'

if(!globalThis.gc)throw Error('--expose-gc가 필요합니다')
const args=process.argv.slice(2),why=args.includes('--why')
const trips=args.filter(a=>!a.startsWith('--')).map(a=>a.split(':'))
if(!trips.length)trips.push(['K3','335'],['K7','729'],['K1','135'],['K3','335'])
const folder=fs.mkdtempSync(path.join(os.tmpdir(),'seoul-trips-')),file=path.join(folder,'app.js')
await bundle(file,{app:true})
const stored=JSON.stringify({'ts:prefs:v1':JSON.stringify({quality:'high',time:'12:00'})})
const box=load(`native.load=()=>${JSON.stringify(stored)};native.save=()=>{};native.query='';\n`+fs.readFileSync(file,'utf8'))
const wall=Date.parse('2026-03-20T12:00:00+09:00');let now=0
const turn=()=>new Promise(r=>setTimeout(r))
const step=async n=>{
  for(let i=0;i<n;i++){
    box.evaluate(`game.tick(${now+=16},${wall+now})`)
    // 앱처럼 그린 것이 있을 때만 묶음을 가져간다.
    box.evaluate("if(globalThis.host?.world?.renderer.packer.passes.length&&game.current?.stage!=='loading')host.take();0")
    await turn()
  }
}
const collect=async()=>{for(let i=0;i<4;i++){gc();await turn()}}
await step(20)
box.evaluate("game.resize(1440,810,1);game.layout('#view',0,0,1440,810);globalThis.seen=[]")
const names=['game','world','packer','scene','kit']
for(const [line,station] of trips){
  box.evaluate("document.querySelector('#pause-layer [data-act=exit]')?.click()")
  if(!box.evaluate(`game.depart('${line}',1,'${station}','ride')`))throw Error('출발할 수 없음 '+line+' '+station)
  for(let i=0;i<2000&&!box.evaluate(`game.current?.stage==='on'&&game.current.sim.course.line.code==='${line}'`);i++)await step(5)
  await step(60)
  box.evaluate(`{const w=host.world;seen.push({name:'${line} '+(seen.length+1),refs:[game.current,w,host.packer,w.scene,w.kit].map(v=>new WeakRef(v))})}`)
  await step(5);await collect()
  const {heapUsed,arrayBuffers}=process.memoryUsage()
  console.log(`${line} ${station}: 힙 ${(heapUsed/2**20).toFixed(0)} MB, 배열 ${(arrayBuffers/2**20).toFixed(0)} MB`)
  box.evaluate("game.key('KeyP',true);game.key('KeyP',false)")
  await step(3)
}
await collect()
const left=JSON.parse(box.evaluate('JSON.stringify(seen.slice(0,-1).map(s=>({name:s.name,alive:s.refs.map(r=>!!r.deref())})))'))
  .map(s=>({name:s.name,alive:names.filter((_,i)=>s.alive[i])})).filter(s=>s.alive.length)
for(const s of left)console.log(`남음 ${s.name}: ${s.alive.join(' ')}`)
const errors=[...box.evaluate('game.errors')]
if(errors.length)console.log('오류\n'+errors.join('\n'))
if(why&&left.length){
  await turn()
  const shot=path.join(folder,'heap.heapsnapshot')
  writeHeapSnapshot(shot)
  retainers(shot,['Packer','RailWorld','Game'])
}
fs.rmSync(folder,{recursive:true})
if(!left.length&&!errors.length)console.log('이전 장면이 모두 수거됨')
process.exit(left.length||errors.length?1:0)
