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
  await host.open(p)
  if(host.error)throw Error(host.error)
  let now=performance.now()
  const settle=async()=>{
    for(let i=0,quiet=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  }
  await settle()
  const w=host.world,c=w.course,land=w.city?.land
  // 지형은 다른 모듈이므로 선로가 물은 자리의 답을 실제 지형에서 기록해 넘긴다. 물은 자리마다 [인자..., 답]
  const asked={}
  if(land){
    for(const name of ['plantingClear','ground','railPierClear']){
      const real=land[name].bind(land),seen=new Map();asked[name]=[]
      land[name]=(...a)=>{
        const k=a.join()
        if(!seen.has(k)){const v=real(...a);seen.set(k,v);asked[name].push([...a.slice(0,name==='ground'?2:3),Number(v)])}
        return seen.get(k)
      }
    }
    for(const b of w.track.values())b.dispose()
    w.track.clear();w.core=NaN
    await settle()
    for(const name in asked)delete land[name]
  }
  const chunks=[...w.track].map(([i,b])=>{const ids=[];b.group.traverse(o=>ids.push(o.id));return {index:i,objects:ids}})
  // 타는 편성과 마주 오는 편성. 재질은 묶음의 물체 번호로 찾는다.
  const trains=[w.train,w.traffic?.other].filter(t=>t?.cars[0]?.visible).map(t=>{
    const objects=[]
    for(const car of t.cars)car.traverse(o=>{if(o.isMesh&&o.geometry.attributes.railFinish)objects.push(o.id)})
    return {code:t===w.train?(c.line.train.code==='KeX'?'KeX':c.line.code):c.line.code,vehicle:t===w.train?c.line.train.number:null,
      own:t===w.train,car:w.listenerCar,objects,cars:t.cars.map(car=>[...car.matrixWorld.elements])}
  })
  // 신호등이 읽는 운행 상태
  const s=w.sim,service=s.plan.service,calls=list=>list.map(q=>q.slice(0,3))
  const signal={time:s.serviceTime,position:s.position,last:s.final.index,current:s.current.index,stopped:s.stopped,closed:s.phase==='closed',departure:s.departureTime,
    service:service&&{opposing:service.opposing.map(calls),signal:service.signalTrains?.map(t=>({...t,calls:calls(t.calls)}))}}
  if(!w.track.size)throw Error('선로 칸이 없다')
  const frame=host.take()
  return {buffer:frame,port:JSON.stringify({asked,signal,trains,line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks}),errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(math()+fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  const value=JSON.parse(port)
  // 긴 수 목록은 이진 배열로 줄인다.
  for(const k in value.asked)value.asked[k]=Float64Array.from(value.asked[k].flat())
  fs.writeFileSync(path.join(out,p.id+'.port'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',value.chunks.length)
}
