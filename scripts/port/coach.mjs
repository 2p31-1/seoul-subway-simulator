// Reference digests of the coach meshes, for native/metal/src/port/tests/coach.rs.
//   cargo build --release --target wasm32-unknown-unknown -p seoul-math   (in native/metal/src/port)
//   node scripts/port/coach.mjs <seoul_math.wasm> [--dump <case> <file>]
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath,pathToFileURL} from 'node:url'
import {rolldown} from 'rolldown'
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..')
const [wasm,flag,only,target]=process.argv.slice(2)
// Elementary functions of Chrome (pow and hypot agree already).
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{})
for(const [name,f] of Object.entries(instance.exports))if(name.startsWith('js_'))Math[name.slice(3)]=f

const modules=['cab','interior','seoul-saloon','fleet','geometry','shell','gtx-interior','light-rail-interior','saloon-profile',
  'seated-load','handle-layout','crew-window','metro-desk','airport-desk','saloon-seats']
const name=m=>m.replace(/-(.)/g,(_,c)=>c.toUpperCase())
const out=path.join(root,'.cache/port')
fs.mkdirSync(out,{recursive:true})
const bundle=await rolldown({input:'entry',platform:'node',logLevel:'silent',plugins:[{name:'entry',
  resolveId:id=>id==='entry'?id:undefined,
  load:id=>id==='entry'?modules.map(m=>`export * as ${name(m)} from ${JSON.stringify(path.join(root,'src/train',m+'.ts'))}`).join('\n'):undefined}]})
await bundle.write({file:path.join(out,'coach.mjs'),format:'esm'});await bundle.close()
const w=await import(pathToFileURL(path.join(out,'coach.mjs')))

const rotl=(x,n)=>x<<n|x>>>32-n
function digest(words){
  let a=0x9747b28c|0,b=0x3c6ef372|0
  for(const x of words){
    a=Math.imul(rotl(a^x,13),0x9e3779b1)
    b=Math.imul(rotl(b^x,17),0x85ebca77)+1|0
  }
  return (a>>>0).toString(16).padStart(8,'0')+(b>>>0).toString(16).padStart(8,'0')
}
const bits=list=>new Uint32Array(new Float64Array(list).buffer)
const streams=['position','normal','color','railFinish','railSlide','uv']
const result={}
let dumped=false
function numbers(id,list){result[id]=[list.length,digest(bits(list))];dump(id,{list})}
function dump(id,data){
  if(flag!=='--dump'||id!==only)return
  fs.writeFileSync(target,JSON.stringify(data));dumped=true
}
function mesh(id,m){
  const entry={},data={}
  for(const kind of w.geometry.kinds){
    const p=m.data[kind]
    if(!p.index.length)continue
    const g=p.geometry(),sphere=g.boundingSphere
    const arrays=streams.map(s=>g.getAttribute(s).array)
    const words=a=>a instanceof Float32Array?new Uint32Array(a.buffer):a
    entry[kind]=[p.pos.length/3,p.index.length,...arrays.map(a=>digest(words(a))),digest(new Uint32Array(p.index)),
      digest(bits([...sphere.center,sphere.radius]))]
    if(id===only)data[kind]={...Object.fromEntries(streams.map((s,i)=>[s,[...arrays[i]]])),index:p.index}
  }
  result[id]=entry
  dump(id,data)
}
const {getTrainSpec}=w.fleet,{carSpace}=w.shell,{CoachMesh}=w.geometry
const tokyo=['G','M','Mb','H','T','C','Y','F','Z','N','A','I','S','E']
const seoul=['K1','K2','K2S','K2D','K3','K4','K5','K6','K7','K8','K9','Ka','Kb','Kc','Kd','Ke','KeX','Kf','Kg','Kh','Ki','Kj','Kk','Kl','Km','Kn','Ko','Kp']
const trains=[...tokyo,...seoul].map(c=>[c]).concat([['K1','311047'],['K1','5111'],['K1','312014'],['K5','5001']])
const bool=[false,true]
for(const [code,vehicle] of trains){
  const f=getTrainSpec(code,vehicle),id=vehicle?code+'-'+vehicle:code,k=code.startsWith('K')
  const g=carSpace(f,true)
  for(const unoccupied of bool){const m=new CoachMesh(!unoccupied);w.cab.driverCab(m,f,g,unoccupied);mesh(`cab/${id}/${unoccupied}`,m)}
  for(const cab of bool)for(const [detailed,distant] of [[true,false],[false,false],[false,true]]){
    const m=new CoachMesh(detailed,distant,cab&&!detailed)
    w.interior.passengerSpace(m,f,carSpace(f,cab),cab)
    mesh(`saloon/${id}/${cab?'cab':'coach'}/${distant?'distant':detailed?'detailed':'plain'}`,m)
  }
  const p=w.cab.cabPosition(f),h=w.cab.masterPosition(f),values=[p.x,p.y,p.z,h.x,h.y,h.z]
  for(const brake of bool){const q=w.cab.rotaryPosition(f,brake);values.push(q.x,q.y,q.z)}
  if(k)values.push(...Object.values(w.crewWindow.crewLimits(f)),...Object.values(w.crewWindow.crewWindow(f)).map(Number))
  const kinds={regular:0,maternity:1,priority:2},plan=w.saloonProfile.saloonProfile(f),rail=w.saloonProfile.lightRailProfile(f.code)
  if(plan)values.push(...['count','pitch','seat','priority','strap','aisle','border','stripe','width'].map(n=>plan[n]))
  if(rail)values.push(rail.count,rail.pitch,rail.seat,rail.strap,rail.deck)
  values.push(Number(w.saloonProfile.doorMonitor(f)),Number(w.handleLayout.handleLayout(f.code,f.number)==='twin'))
  for(const side of [-1,1]){
    for(const mid of [-4.6,-.005,0,4.6])for(let i=0;i<7;i++){
      for(const priority of bool)values.push(kinds[w.saloonProfile.seatKind(f,side,mid,i,priority)])
      if(plan){const s=w.saloonProfile.mouldedSeat(f,side,mid,i,i===2);values.push(s.z,s.pitch,Number(s.pink))}
    }
    for(const car of [0,1,f.count-1]){const s=w.saloonProfile.passengerSeat(f,car,side);values.push(s.side,s.z)}
  }
  numbers(`values/${id}`,values)
  const riders=[]
  for(const car of [0,3])for(const density of [.1,.45,.9])for(const count of [6,7]){
    const seats=w.seatedLoad.seatPlan(car,density,count,6,k?f:undefined),reserved=w.seatedLoad.priorityPlan(car,density,3,4,k&&code!=='K3'?f:undefined)
    for(let i=0;i<count*6+2;i++){const p=seats(i%11!==5);riders.push(p?p.style:-1,p?p.height:-1)}
    for(let i=0;i<12;i++){const p=reserved();riders.push(p?p.style:-1,p?p.height:-1)}
    riders.push(w.seatedLoad.occupiedSeats(car,density,42,f),w.seatedLoad.occupiedSeats(car,density,48),w.seatedLoad.seatTier(car,density,count,6,f))
  }
  numbers(`riders/${id}`,riders)
  for(const s of [-1,1]){
    const m=new CoachMesh(true)
    if(rail){w.lightRailInterior.lightRailDoor(m,f,s,1.25);w.lightRailInterior.lightRailEnds(m,f,carSpace(f,false),s>0)}
    if(code==='Ko'){
      for(const over of bool)w.gtxInterior.gtxDisplay(m,f,s,-.4,over)
      for(let i=0;i<3;i++)w.gtxInterior.gtxVestibule(m,f,s,f.doors[i],i)
    }
    if(rail||code==='Ko')mesh(`door/${id}/${s}`,m)
  }
  if(code==='K3'||code==='Ko')for(let car=0;car<f.count;car++){
    const m=new CoachMesh(true);w.seoulSaloon.individualEndBay(m,f,carSpace(f,car>0&&car<f.count-1),car);mesh(`bay/${id}/${car}`,m)
  }
}
for(const brake of bool){const m=new CoachMesh();w.cab.rotaryHandle(m,brake);mesh('handle/rotary/'+brake,m)}
for(const k of bool)for(const two of bool){const m=new CoachMesh();w.cab.masterHandle(m,k,two);mesh(`handle/master/${k}/${two}`,m)}
{
  const list=[]
  for(let hour=-2;hour<27;hour+=.37)for(const [place,transfers] of [['',0],['강남',2],['청산',0],['구로',5]])list.push(w.seatedLoad.seatDensity(hour,place,transfers))
  for(const l of ['single','twin'])for(const brake of bool)for(let n=-10;n<7;n++)list.push(w.handleLayout.handleAngle(l,n,brake))
  for(const [c,v] of [['K1'],['K1','5011'],['K1','311082'],['K1','311983'],['K1','311900'],['Kc','321914'],['Kc','321015'],['Kd'],['Kd','351928'],['Kd','351129'],['K2','2017']])
    list.push(Number(w.handleLayout.handleLayout(c,v)==='twin'))
  for(const six of bool)for(const two of bool)for(const key of ['cctv','pressure','speed','lamps','consist','map','sheet'])
    list.push(...w.metroDesk.fascia(-.4,1.15,-9.8,key,.025,six,two)(.07,-.11))
  numbers('common',list)
}
if(flag==='--dump'){
  if(!dumped)throw Error('no such case '+only)
}else{
  const file=path.join(root,'native/metal/src/port/tests/coach.json')
  fs.mkdirSync(path.dirname(file),{recursive:true})
  fs.writeFileSync(file,'{\n'+Object.entries(result).map(([k,v])=>JSON.stringify(k)+':'+JSON.stringify(v)).join(',\n')+'\n}\n')
  console.log(Object.keys(result).length,'cases')
}
