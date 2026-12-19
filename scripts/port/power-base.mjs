// 전봇대·송전탑의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 전력선을 이식 코드로 다시 만드는 데 필요한 값을 적는다.
//   node scripts/port/power-base.mjs <포즈> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.power가 생긴다. cargo run -p seoul-port --features oracle --example power-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
const [term,out]=process.argv.slice(2)
if(!out){console.error('power-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','scene-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const w=host.world,c=w.course,power=w.city?.land?.power
  if(!power?.tiles.size)throw Error('전력선이 없는 포즈')
  const objects=[]
  for(const b of power.tiles.values())b.group.traverse(o=>objects.push(o.id))
  // 열쇠는 칸 번호*2 + 송전탑 여부
  const port=JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},tiles:[...power.tiles.keys()],objects})
  return {buffer:host.take(),port,errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),[term])){
  const context=load(fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.power'),encode(JSON.parse(port)))
  const tiles=JSON.parse(port).tiles
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','전봇대 칸',tiles.filter(k=>k%2===0).length,'송전탑 칸',tiles.filter(k=>k%2!==0).length)
}
