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
  const settle=async()=>{
    await host.open(p)
    if(host.error)throw Error(host.error)
    let quiet=0,now=performance.now()
    for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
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
  const chunks=[...w.track].map(([i,b])=>{const ids=[];b.group.traverse(o=>ids.push(o.id));return {index:i,objects:ids}})
  return {buffer:host.take(),port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},chunks,asked}),errors:host.errors}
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
