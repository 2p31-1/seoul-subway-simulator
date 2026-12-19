// 도시의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 도시를 이식 코드로 다시 만드는 데 필요한 값을 적는다.
//   PORT_MATH_WASM=<seoul_math.wasm> node scripts/port/city-base.mjs <포즈> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.city가 생긴다. cargo run -p seoul-port --features oracle --example city-swap 이 읽는다.
// 지형은 다른 모듈이므로 도시가 물은 자리의 답(땅 높이, 선로, 물, 건축 한계)을 실제 지형에서 기록해 넘긴다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
import {useChromeMath} from './chrome-math.mjs'
useChromeMath()
const [term,out]=process.argv.slice(2)
if(!out){console.error('city-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','scene-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  let now=performance.now()
  const settle=async()=>{
    for(let i=0,quiet=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  }
  await settle()
  const w=host.world,city=w.city,land=city.land,c=w.course
  if(!land)throw Error('도시가 없는 포즈')
  // 물은 자리마다 [인자..., 답]
  const asked={},record=(o,name)=>{
    const real=o[name].bind(o),seen=new Map();asked[name]=[]
    o[name]=(...a)=>{
      const k=a.join()
      if(!seen.has(k)){const v=real(...a);seen.set(k,v);asked[name].push([...a,v===-Infinity?-1e9:Number(v)])}
      return seen.get(k)
    }
  }
  for(const name of ['ground','onTrack','water','roadBase'])record(land,name)
  record(city.envelope,'floor')
  // 지형이 지평선에 더하는 선로와 교량은 도시의 몫이 아니므로 웹 물체로 남긴다.
  const rows=[],skyline=land.skyline.bind(land)
  land.skyline=(b,x,z,tower)=>{
    const rest=new (Object.getPrototypeOf(b.constructor))(c,b.kit,'land skyline')
    skyline(rest,x,z,row=>{rows.push(row.slice(0,6));tower(row)})
    const group=rest.finish().group
    group.traverse(o=>{o.castShadow=o.receiveShadow=false;o.layers.enable(6)})
    city.scene.add(group)
  }
  for(const b of city.built.values())b.dispose()
  city.built.clear();city.last='';city.farKey=''
  city.distantCity.previous='';city.icons.dispose()
  await settle()
  // 이식 코드가 이름으로 재질을 찾는다.
  city.icons.mesh.material.name='Seoul landmarks';city.distantCity.blocks.material.name='distant-seoul'
  const ids=o=>{const list=[];o?.traverse(m=>list.push(m.id));return list}
  const roads={},{x,z}=city.origin
  for(let i=Math.floor((x-4200)/250);i<=Math.floor((x+4200)/250);i++)for(let j=Math.floor((z-4200)/250);j<=Math.floor((z+4200)/250);j++)
    if(land.roads[i+','+j])roads[i+','+j]=land.roads[i+','+j]
  return {buffer:host.take(),errors:host.errors,port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},
    mode:w.light??w.lightMode??w.mode??null,tiles:[...city.built.keys()].map(k=>k.split(',').map(Number)),last:city.last,origin:[x,z],rows,asked,roads:JSON.stringify(roads),
    streets:[...land.streets.keys()].map(k=>k.split(',').map(Number)),eye:city.seen??null,
    objects:[...[...city.built.values()].flatMap(b=>ids(b.group)),...ids(city.horizon.group),...ids(city.farRoads.group),
      ...ids(city.icons.mesh),...ids(city.distantCity.blocks)],
    clear:!!city.distantCity.blocks?.visible})}
}
for(const p of selectPoses(await loadPoses(),[term])){
  // 장면 코드를 실행하기 전에 Math를 Chrome의 값으로 바꾼다. 끝자리가 다르면 기록한 자리를 찾지 못한다.
  const context=load(''),math=context.evaluate('Math')
  for(const name of Object.getOwnPropertyNames(Math))if(typeof Math[name]==='function')math[name]=Math[name]
  context.evaluate(fs.readFileSync(code,'utf8'))
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  const value=JSON.parse(port)
  // 긴 수 목록은 이진 배열로 줄인다.
  for(const k in value.asked)value.asked[k]={width:value.asked[k][0]?.length??0,values:Float64Array.from(value.asked[k].flat())}
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.city'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',value.tiles.length,value.last,Object.entries(value.asked).map(([k,v])=>k+' '+v.values.length/(v.width||1)).join(', '))
}
