// 역 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 서 있는 역마다 물체 번호와 문 상태를 적는다.
//   node scripts/port/station-base.mjs <포즈,포즈|포즈 파일.json> 폴더
// 폴더에 <포즈>.scn과 <포즈>.port가 생긴다. cargo run -p seoul-port --features oracle --example station-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
const [term,out]=process.argv.slice(2)
if(!out){console.error('station-base.mjs <포즈|파일.json> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','station-host-'+process.pid+'.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const source=fs.readFileSync(code,'utf8')
fs.unlinkSync(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const w=host.world,c=w.course,s=host.sim
  const stations=[...w.stations.values()].filter(v=>!v.pending).map(v=>{
    const objects=[]
    v.group.traverse(o=>objects.push(o.id))
    return {index:v.st.index,objects,open:v.st.index===s.current.index?s.doors:0}
  })
  const frame=host.resync(now+=125)
  return {buffer:frame,errors:host.errors,port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},net:Object.values(w.net),stations,elapsed:s.elapsed})}
}
const poses=term.endsWith('.json')?JSON.parse(fs.readFileSync(term,'utf8')):selectPoses(await loadPoses(),term.split(','))
for(const p of poses){
  const context=load(source,'scene-host.js')
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  const value=JSON.parse(port)
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.port'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB',value.stations.map(s=>value.track.stops?.length+':'+s.index+' 물체 '+s.objects.length).join(', '))
}
