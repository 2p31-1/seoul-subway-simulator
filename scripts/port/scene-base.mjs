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
const [term,out]=process.argv.slice(2)
if(!out){console.error('scene-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','scene-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const run=async p=>{
  // 타는 편성이 받은 값을 처음부터 모은다. 화면의 쪽 넘김은 값이 처음 온 때부터 센다.
  const told=[],build=host.RailWorld.prototype.buildTrain
  host.RailWorld.prototype.buildTrain=function(){
    build.call(this)
    const t=this.train,update=t.update
    told.length=0
    t.update=function(...a){told.push(a);return update.apply(this,a)}
  }
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const w=host.world,c=w.course
  const chunks=[...w.track].map(([i,b])=>{const ids=[];b.group.traverse(o=>ids.push(o.id));return {index:i,objects:ids}})
  // 타는 편성과 마주 오는 편성. 재질은 묶음의 물체 번호로 찾는다.
  const trains=[w.train,w.traffic?.other].filter(t=>t?.cars[0]?.visible).map(t=>{
    const objects=[],all=[]
    for(const car of t.cars)car.traverse(o=>{if(o.isMesh&&!o.isInstancedMesh){all.push(o.id);if(o.geometry.attributes.railFinish)objects.push(o.id)}})
    return {code:t===w.train?(c.line.train.code==='KeX'?'KeX':c.line.code):c.line.code,vehicle:t===w.train?c.line.train.number:null,
      own:t===w.train,car:w.listenerCar,objects,all,visible:t.cars.map(car=>car.visible),cars:t.cars.map(car=>[...car.matrixWorld.elements])}
  })
  const sim=w.sim,booked=sim.plan.train
  const run={destination:sim.destination,number:booked?.number??null,type:booked?.type??null,calls:sim.calls.map(c=>c.stop.name),
    clock:sim.plan.service?sim.serviceTime:sim.environmentStart/1000+9*3600+sim.elapsed}
  const words=([speed,notch,left,right,time,next,atStation=false,limit=0,side=0,remaining])=>
    ({speed,notch,left,right,time,next,atStation,limit,side,remaining:Number.isFinite(remaining)?remaining:null})
  if(told.length){
    const last=told.at(-1),[,,,,,,,,,,display,changeover,brakes]=last
    // 같은 값이 이어지면 하나만 둔다.
    run.before=told.slice(0,-1).map(words).filter((v,i,l)=>!i||JSON.stringify(v)!==JSON.stringify(l[i-1]))
    run.told={...words(last),display:display??null,changeover:!!changeover,
      brakes:brakes?{cars:brakes.cars.map(c=>({...c})),cutOut:brakes.cutOut,regen:brakes.regen,air:brakes.air}:null}
  }
  const frame=host.take()
  return {buffer:frame,port:JSON.stringify({trains,run,line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks}),errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.port'),encode(JSON.parse(port)))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',JSON.parse(port).chunks.length)
}
