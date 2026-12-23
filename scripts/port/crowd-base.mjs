// 승객·보행자 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 승객 배치에 들어간 값과 웹이 그린 결과를 적는다.
//   node scripts/port/crowd-base.mjs <포즈,포즈|포즈 파일.json> 폴더
// 폴더에 <포즈>.scn과 <포즈>.port가 생긴다. cargo run -p seoul-port --features oracle --example crowd-swap 이 읽는다.
// PORT_MATH_WASM에 seoul_math.wasm을 지정한다. 이식 코드와 같은 Chrome의 산술로 실행한다.
// 포즈에 seconds를 주면 그만큼 운행을 진행하고, end를 주면 종점 하차로 놓는다. 자유 시점에서 aim을 주면
// 걷는 승객('platform')이나 보행자('street')가 가장 모인 곳을 aim.back m 떨어져 본다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
import {exactMath} from './coverage-trace.mjs'
const [term,out]=process.argv.slice(2)
if(!out){console.error('crowd-base.mjs <포즈|파일.json> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','crowd-host-'+process.pid+'.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
// 모듈 안에만 있는 값 셋을 밖에서 볼 수 있게 한다. 동작은 바꾸지 않는다.
let source=exactMath()+fs.readFileSync(code,'utf8')
fs.unlinkSync(code)
function expose(from,to){
  const n=source.split(from).length-1
  if(n!==1)throw Error(`묶음에서 '${from}'를 ${n}번 찾음`)
  source=source.replace(from,to)
}
expose('new Passengers(this.scene)','watchPassengers(new Passengers(this.scene))')
expose('populations = /* @__PURE__ */ new WeakMap()','populations = globalThis.walkers = new WeakMap()')
expose('function platformExits(','globalThis.platformExits=platformExits;function platformExits(')

const run=async p=>{
  const frames=[]
  let unloading=0
  globalThis.watchPassengers=people=>{
    const update=people.update.bind(people)
    people.update=(t,s,car,eye,enabled)=>{
      const c=s.course
      frames.push({position:s.position,speed:s.speed,phase:s.phase,doors:s.doors,stage:s.stage,elapsed:s.elapsed,
        clock:s.plan.service?s.serviceTime:s.environmentStart/1000+32400+s.elapsed,
        current:s.current.index,target:s.target.index,last:s.final.index,unloading,enabled,car,eye:eye.toArray(),
        worlds:t.cars.map(g=>{g.updateWorldMatrix(true,false);return [...g.matrixWorld.elements,g.rotation.y]}),
        exits:c.stations.map(st=>[st.index,platformExits(c,st).map(e=>[e.d,e.x,e.y,e.endD,e.endX,e.endY,e.width,e.steps])]).filter(e=>e[1].length)})
      return update(t,s,car,eye,enabled,unloading)
    }
    return people
  }
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const w=host.world,s=host.sim,c=w.course
  if(p.end){s.phase='end';s.doors=1}
  for(let t=0;t<(p.seconds??0);t+=.125){
    if(p.end){s.elapsed+=.125;unloading+=.125}else s.step(.125)
    host.render(now+=125)
  }
  if(p.aim){
    const at=[],f=w.flight
    if(p.aim.at==='platform')for(const [key,m] of w.passengers.people)if(key<10&&m.visible)
      for(let i=0;i<m.count;i++)at.push([...m.instanceMatrix.array.slice(i*16+12,i*16+15)])
    if(p.aim.at==='street')for(const list of walkers.get(w.kit)?.tiles.values()??[])for(const v of list)if(v.rank<.5)at.push([(v.a.x+v.b.x)/2,(v.a.y+v.b.y)/2,(v.a.z+v.b.z)/2])
    const near=a=>at.filter(b=>Math.hypot(a[0]-b[0],a[2]-b[2])<(p.aim.at==='street'?20:5)).length
    const best=at.sort((a,b)=>near(b)-near(a))[0]
    if(!best)throw Error('볼 사람이 없음')
    const yaw=c.frame(s.position).yaw+(p.aim.yaw??0)*Math.PI/180,back=p.aim.back??5,up=p.aim.up??1.7
    f.position.set(best[0]+Math.sin(yaw)*back,best[1]+up,best[2]+Math.cos(yaw)*back)
    f.unsettled=false;f.person.yaw=yaw;f.person.pitch=Math.atan2(1-up,back);f.update=()=>{}
    for(let i=0;i<3;i++)host.render(now+=250)
  }
  const buffer=host.resync(now+=125)
  const column=(m,color)=>{
    const a=m.instanceMatrix.array,k=m.instanceColor?.array,out=[]
    for(let i=0;i<m.count;i++){
      for(let n=0;n<4;n++)for(let r=0;r<3;r++)out.push(a[i*16+n*4+r])
      for(let r=0;r<3;r++)out.push(color&&k?k[i*3+r]:1)
    }
    return Float32Array.from(out)
  }
  const shown=m=>({object:m.id,name:m.name,aboard:m.parent!==w.scene,instances:column(m,true),
    weights:Float32Array.from({length:m.morphTexture?m.count*4:0},(_,i)=>m.morphTexture.image.data[(i>>2)*5+1+i%4]),
    world:[...m.matrixWorld.elements],cast:m.castShadow,receive:m.receiveShadow,order:m.renderOrder,layers:m.layers.mask,
    position:m.geometry.attributes.position.array})
  const web=[...w.passengers.people.values()].filter(m=>m.visible&&m.count).map(shown)
  const crowd=walkers.get(w.kit),street=crowd?.mesh
  if(street?.visible)web.push(shown(street))
  const tiles=[...crowd?.tiles??[]].filter(([g])=>g.visible&&g.parent).map(t=>t[1].map(v=>({...v,a:v.a.toArray(),b:v.b.toArray()})))
  return {buffer,errors:host.errors,counts:web.map(m=>m.name+' '+m.instances.length/15),
    port:{line:c.line,dir:c.dir,track:{...c.track,service:undefined},frames,web,tiles,
      street:{eye:w.camera.position.toArray(),elapsed:s.elapsed,clock:frames.at(-1).clock,enabled:!!w.riverBus&&host.prefs.passengers,low:host.prefs.quality==='low'}}}
}
const poses=term.endsWith('.json')?JSON.parse(fs.readFileSync(term,'utf8')):selectPoses(await loadPoses(),term.split(','))
for(const p of poses){
  const context=load(source,'scene-host.js')
  context.input=JSON.stringify(p)
  const {buffer,port,errors,counts}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  // 다른 문맥에서 만든 배열은 형식 검사를 통과하지 못하므로 여기서 다시 만든다.
  const local=v=>ArrayBuffer.isView(v)?Float32Array.from(v):Array.isArray(v)?v.map(local):v&&typeof v==='object'?Object.fromEntries(Object.entries(v).map(([k,x])=>[k,local(x)])):v
  const exact=JSON.parse(JSON.stringify({line:port.line,dir:port.dir,track:port.track}))
  fs.writeFileSync(path.join(out,p.id+'.port'),encode({...exact,...local({frames:port.frames,web:port.web,tiles:port.tiles,street:port.street})}))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB',port.frames.length+'번 갱신','|',counts.join(', ')||'보이는 사람 없음')
}
