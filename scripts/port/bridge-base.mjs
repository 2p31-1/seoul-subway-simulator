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
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const ids=o=>{const list=[];o?.traverse(m=>list.push(m.id));return list}
  const bridges=[...w.rivers.current].map(([i,b])=>({a:w.rivers.events[i].a,b:w.rivers.events[i].b,objects:ids(b.group)}))
  const chunks=[...w.track].map(([i,b])=>({index:i,objects:ids(b.group)}))
  return {buffer:host.take(),errors:host.errors,port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks,bridges,
    far:last&&{x:last[0],z:last[1],mode:last[2],visible:last[3],d:last[4]??null,objects:ids(far.group)}})}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(math+fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  const value=JSON.parse(port)
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.bridge'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','칸',value.chunks.length,'교량',value.bridges.length,'원경',value.far?.objects.length??0)
}
