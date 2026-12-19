// 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 이식 코드로 바꿔 그릴 부분의 물체 번호와 노선을 적는다.
//   node scripts/port/scene-base.mjs cab-k3-oksu 폴더
// 폴더에 <포즈>.scn과 <포즈>.port가 생긴다. cargo run -p seoul-port --features oracle --example scn-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
import {measure} from './ruler.mjs'
const [term,out]=process.argv.slice(2)
if(!out){console.error('scene-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','scene-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const w=host.world,c=w.course
  const chunks=[...w.track].map(([i,b])=>{const ids=[];b.group.traverse(o=>ids.push(o.id));return {index:i,objects:ids}})
  // 타는 편성과 마주 오는 편성. 재질은 묶음의 물체 번호로 찾는다.
  const trains=[w.train,w.traffic?.other].filter(t=>t?.cars[0]?.visible).map(t=>{
    const objects=[]
    for(const car of t.cars)car.traverse(o=>{if(o.isMesh&&o.geometry.attributes.railFinish)objects.push(o.id)})
    return {code:t===w.train?(c.line.train.code==='KeX'?'KeX':c.line.code):c.line.code,vehicle:t===w.train?c.line.train.number:null,
      own:t===w.train,car:w.listenerCar,objects,cars:t.cars.map(car=>[...car.matrixWorld.elements])}
  })
  // 인쇄물과 운전실 화면이 읽는 운행 상태. world.ts의 buildTrain과 locate가 넘기는 값이다.
  const s=w.sim,at=s.stopped?s.current:s.target
  const ride={destination:s.destination,number:s.plan.train?.number??null,type:s.plan.train?.type??null,calls:s.calls.map(c=>c.stop.name),
    clock:s.plan.service?s.serviceTime:s.environmentStart/1000+9*3600+s.elapsed,car:w.listenerCar,position:s.position,ride:s.mode==='ride',
    state:{speed:s.velocity,notch:s.notch,left:s.left,right:s.right,time:s.elapsed,next:at.stop.name,atStation:s.stopped,limit:s.lineSpeed,
      side:c.doorSide(at),remaining:s.stopped?0:s.target.d-s.position},display:w.dispatch?.update(s)??null,brakes:s.brakes??null,changeover:s.changeover??null}
  // 안내 화면의 쪽은 역이 바뀐 때부터 센다. 포즈마다 그때가 달라 여기서 다시 센다. cab-swap도 똑같이 한다.
  const v=ride.state,tell=next=>w.train.update(v.speed,v.notch,v.left,v.right,v.time,next,v.atStation,v.limit,v.side,v.remaining,
    w.dispatch?.update(s),s.changeover,s.brakes)
  tell('');tell(v.next);host.render(now+=250)
  const net=Object.values(w.net).map(l=>({...l,path:[]}))
  const frame=host.take()
  return {buffer:frame,port:JSON.stringify({trains,ride,net,line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks}),errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(fs.readFileSync(code,'utf8'),code,measure&&{measure})
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.port'),encode(JSON.parse(port)))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',JSON.parse(port).chunks.length)
}
