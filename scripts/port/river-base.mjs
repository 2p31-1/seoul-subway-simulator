// 한강버스의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 한강버스의 update가 받은 값과 웹 물체의 번호를 적는다.
//   PORT_MATH_WASM=<seoul_math.wasm> node scripts/port/river-base.mjs <포즈,포즈> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.river가 생긴다. cargo run -p seoul-port --features oracle --example river-swap 이 읽는다.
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
if(!out){console.error('river-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','river-host-'+process.pid+'.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const source=fs.readFileSync(code,'utf8')
fs.unlinkSync(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  const bus=host.world.riverBus,update=bus.update.bind(bus)
  let last
  bus.update=(eye,clock,mode,low)=>{last={eye:eye.toArray(),clock,mode,low};update(eye,clock,mode,low)}
  let now=performance.now()
  for(let i=0,quiet=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  // 웹의 이름 없는 재질. 이식 코드가 이름으로 재질을 찾는다.
  const names=[[bus.shell,'shell'],[bus.lights,'lights'],[bus.signs,'signs'],[bus.spray?.material,'foam'],[bus.channel?.lamps.material,'channel lamps']]
  for(const [m,name] of names)if(m)m.name='River bus '+name
  const objects=[],seen=[]
  bus.root.traverse(m=>objects.push(m.id))
  bus.root.traverseVisible(m=>{if(m.name)seen.push(m.name)})
  const buffer=host.resync(now+=250)
  return {buffer,errors:host.errors,seen,port:JSON.stringify({...last,objects})}
}
for(const p of selectPoses(await loadPoses(),term.split(','))){
  const context=load(''),math=context.evaluate('Math')
  for(const name of Object.getOwnPropertyNames(Math))if(typeof Math[name]==='function')math[name]=Math[name]
  context.evaluate(source)
  context.input=JSON.stringify(p)
  const {buffer,port,errors,seen}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.river'),encode(JSON.parse(port)))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB |',seen.join(', ')||'보이는 것 없음')
}
