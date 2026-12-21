// 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 이식 코드로 바꿔 그릴 부분의 물체 번호와 노선을 적는다.
//   PORT_MATH_WASM=seoul_math.wasm node scripts/port/scene-base.mjs cab-k3-oksu 폴더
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
// 묶음 안의 Math도 Chrome과 같게 한다. 그래야 이식 결과와 바이트까지 견줄 수 있다.
const math=()=>{
  const wasm=fs.readFileSync(process.env.PORT_MATH_WASM??'')
  const names=['sin','cos','tan','asin','acos','atan','atan2','exp','expm1','log','log1p','log2','log10','cbrt','asinh','sinh','tanh']
  return `{const e=new WebAssembly.Instance(new WebAssembly.Module(Uint8Array.from(${JSON.stringify([...wasm])}))).exports
for(const n of ${JSON.stringify(names)}){const f=e['js_'+n];Math[n]=n==='atan2'?(y,x)=>f(+y,+x):x=>f(+x)}}\n`
}
const run=async p=>{
  // 타는 편성이 받은 값을 처음부터 모은다. 화면의 쪽 넘김은 값이 처음 온 때부터 센다.
  const told=[],build=host.RailWorld.prototype.buildTrain
  host.RailWorld.prototype.buildTrain=function(){
    build.call(this)
    const t=this.train,update=t.update
    told.length=0
    t.update=function(...a){told.push(a);return update.apply(this,a)}
  }
  let now=performance.now()
  // 역의 문과 정차 표시기가 마지막으로 받은 값
  const states=new Map(),watch=()=>{
    for(const [i,s] of host.world.stations)if(!states.has(i)){
      const update=s.update.bind(s);states.set(i,[0,0,null])
      s.update=(doors,elapsed,at)=>{states.set(i,[doors,elapsed,Number.isFinite(at)?at:null]);return update(doors,elapsed,at)}
    }
  }
  const settle=async()=>{
    await host.open(p)
    if(host.error)throw Error(host.error)
    states.clear()
    let quiet=0
    for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));watch();host.render(now+=250);quiet=host.pending()?0:quiet+1}
  }
  await settle()
  // 선로 칸은 지형에 높이와 빈자리를 묻는다. 답을 적어 두면 이식 코드가 같은 답을 쓴다.
  // 교각 자리처럼 처음 한 번만 묻는 것도 있어 장면을 새로 열며 적는다.
  const land=host.world.city?.land,asked={}
  if(land){
    const type=Object.getPrototypeOf(land)
    for(const name of ['ground','plantingClear','railPierClear']){
      const list=asked[name]=[],own=type[name],seen=new Map()
      type[name]=function(...q){
        const v=own.apply(this,q),row=[q[0],q[1],name==='ground'?0:q[2]],key=row.join()
        // 불러오는 도중 바뀌는 답은 마지막 것을 남긴다.
        if(seen.has(key))list[seen.get(key)]=+v
        else if(!(name==='railPierClear'&&q[3])){list.push(...row,+v);seen.set(key,list.length-1)}
        return v
      }
    }
    host.close();await settle()
  }
  const w=host.world,c=w.course
  const chunks=[...w.track].map(([i,b])=>{const ids=[];b.group.traverse(o=>ids.push(o.id))
    // 신호등은 운행 상태에 따라 색이 바뀐다.
    const lens=b.group.children.find(m=>m.isInstancedMesh&&m.geometry.type==='CircleGeometry')
    return {index:i,objects:ids,lamps:lens?[...lens.instanceColor.array]:[]}})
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
  // 인쇄물과 운전실 화면이 읽는 운행 상태. world.ts의 buildTrain과 locate가 넘기는 값이다.
  const s=w.sim,at=s.stopped?s.current:s.target
  const ride={destination:s.destination,number:s.plan.train?.number??null,type:s.plan.train?.type??null,calls:s.calls.map(c=>({name:c.stop.name,d:c.stop.d})),
    clock:s.plan.service?s.serviceTime:s.environmentStart/1000+9*3600+s.elapsed,car:w.listenerCar,position:s.position,ride:s.mode==='ride',
    state:{speed:s.velocity,notch:s.notch,left:s.left,right:s.right,time:s.elapsed,next:at.stop.name,atStation:s.stopped,limit:s.lineSpeed,
      side:c.doorSide(at),remaining:s.stopped?0:s.target.d-s.position},display:w.dispatch?.update(s)??null,brakes:s.brakes??null,changeover:s.changeover??null}
  // 안내 화면의 쪽은 역이 바뀐 때부터 센다. 포즈마다 그때가 달라 여기서 다시 센다. cab-swap도 똑같이 한다.
  const v=ride.state,tell=next=>w.train.update(v.speed,v.notch,v.left,v.right,v.time,next,v.atStation,v.limit,v.side,v.remaining,
    w.dispatch?.update(s),s.changeover,s.brakes)
  tell('');tell(v.next);host.render(now+=250)
  const words=([speed,notch,left,right,time,next,atStation=false,limit=0,side=0,remaining])=>
    ({speed,notch,left,right,time,next,atStation,limit,side,remaining:Number.isFinite(remaining)?remaining:null})
  if(told.length){
    const last=told.at(-1),[,,,,,,,,,,display,changeover,brakes]=last
    // 같은 값이 이어지면 하나만 둔다.
    run.before=told.slice(0,-1).map(words).filter((v,i,l)=>!i||JSON.stringify(v)!==JSON.stringify(l[i-1]))
    run.told={...words(last),display:display??null,changeover:!!changeover,
      brakes:brakes?{cars:brakes.cars.map(c=>({...c})),cutOut:brakes.cutOut,compressor:brakes.compressor,regen:brakes.regen,air:brakes.air}:null}
  }
  const stations=[...w.stations].map(([index,s])=>{const objects=[];s.group.traverse(o=>objects.push(o.id));return {index,objects,state:states.get(index)}})
  const board={elapsed:s.elapsed,position:s.position,stopped:s.stopped,phase:s.phase,current:s.current.index,target:s.target.index,
    last:s.final.index,calls:s.calls.map(c=>c.index),serviceTime:s.serviceTime,environmentStart:s.environmentStart}
  const net=Object.values(w.net).map(l=>({...l,path:[]}))
  const frame=host.take()
  return {buffer:frame,port:JSON.stringify({trains,run,ride,net,line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks,stations,board,copies:[...w.kit.copies.keys()],asked}),errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(math()+fs.readFileSync(code,'utf8'),code,measure&&{measure})
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.port'),encode(JSON.parse(port)))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',JSON.parse(port).chunks.length)
}
