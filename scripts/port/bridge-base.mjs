// 교량과 선로 칸의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 이식 코드로 다시 만들 물체의 번호와 만든 인자를 적는다.
//   PORT_MATH_WASM=seoul_math.wasm node scripts/port/bridge-base.mjs <포즈> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.bridge가 생긴다. cargo run -p seoul-port --features oracle --example bridge-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
const [term,out]=process.argv.slice(2)
if(!out||!process.env.PORT_MATH_WASM){console.error('PORT_MATH_WASM=seoul_math.wasm node bridge-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','bridge-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
// 묶음 안의 Math도 Chrome과 같게 한다.
const wasm=fs.readFileSync(process.env.PORT_MATH_WASM)
const names=['sin','cos','tan','asin','acos','atan','atan2','exp','expm1','log','log1p','log2','log10','cbrt','asinh','sinh','tanh']
const math=`{const e=new WebAssembly.Instance(new WebAssembly.Module(Uint8Array.from(${JSON.stringify([...wasm])}))).exports
for(const n of ${JSON.stringify(names)}){const f=e['js_'+n];Math[n]=n==='atan2'?(y,x)=>f(+y,+x):x=>f(+x)}}\n`
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  const w=host.world,c=w.course,far=w.city.bridges
  let last=null
  if(far){
    // 이름 없는 재질이라 이식 쪽에서 찾을 이름을 붙인다.
    far.material.name='far-han-bridges'
    const update=far.update.bind(far);far.update=(...a)=>{last=a;update(...a)}
  }
  let now=performance.now()
  const settle=async()=>{
    for(let i=0,quiet=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  }
  await settle()
  // 선로가 지형에 물은 자리마다 [인자..., 답]을 적는다. 기록하면서 선로 칸을 다시 만든다.
  const land=w.city.land,asked={}
  if(land){
    for(const name of ['ground','plantingClear','railPierClear']){
      const real=land[name].bind(land),seen=new Map();asked[name]=[]
      land[name]=(...a)=>{
        const k=a.join()
        if(!seen.has(k)){const v=real(...a);seen.set(k,v);asked[name].push([...a,Number(v)])}
        return seen.get(k)
      }
    }
    for(const b of w.track.values())b.dispose()
    w.track.clear();w.core=NaN
    for(const name in asked)asked[name].length=0
    await settle()
  }
  const ids=o=>{const list=[];o?.traverse(m=>list.push(m.id));return list}
  const bridges=[...w.rivers.current].map(([i,b])=>({a:w.rivers.events[i].a,b:w.rivers.events[i].b,objects:ids(b.group)}))
  const chunks=[...w.track].map(([i,b])=>({index:i,objects:ids(b.group)}))
  return {buffer:host.take(),errors:host.errors,port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks,bridges,asked,
    far:last&&{x:last[0],z:last[1],mode:last[2],visible:last[3],d:last[4]??null,objects:ids(far.group)}})}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(math+fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  const value=JSON.parse(port)
  // 긴 수 목록은 이진 배열로 줄인다.
  for(const k in value.asked)value.asked[k]={width:value.asked[k][0]?.length??0,values:Float64Array.from(value.asked[k].flat())}
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.bridge'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',value.chunks.length,'교량',value.bridges.length,'원경',value.far?.objects.length??0)
}
