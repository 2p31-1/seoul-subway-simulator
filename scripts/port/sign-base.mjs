// 역 표지의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 보이는 역의 표지를 이식 코드로 다시 그리는 데 필요한 값을 적는다.
//   node scripts/port/sign-base.mjs <포즈,포즈…> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.signs가 생긴다. cargo run -p seoul-port --features oracle --example sign-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
const [terms,out]=process.argv.slice(2)
if(!out){console.error('sign-base.mjs <포즈,포즈…> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','sign-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  const w=host.world,c=w.course,guides=new Map()
  // 표시기는 본 화면을 그리기 전에 바뀐다. 마지막으로 받은 값을 남긴다.
  const watch=()=>{
    for(const [i,s] of w.stations){
      if(guides.has(i)||!s.labels.updateGuide)continue
      const update=s.labels.updateGuide;guides.set(i,[])
      s.labels.updateGuide=(...a)=>{guides.set(i,a);update(...a)}
    }
  }
  watch()
  let quiet=0,now=performance.now()
  for(let i=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));watch();host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const service=c.track.service
  const port={line:c.line,dir:c.dir,track:{...c.track,service:undefined},calls:service?Object.keys(service.times).map(Number):null,
    network:Object.values(w.net).map(l=>({...l})),stations:[...w.stations].map(([index,s])=>({index,name:s.st.stop.name,guide:guides.get(index)??[]}))}
  return {buffer:host.take(),port:JSON.stringify(port),errors:host.errors}
}
for(const p of selectPoses(await loadPoses(),terms.split(','))){
  const context=load(fs.readFileSync(code,'utf8'),code)
  context.input=JSON.stringify(p)
  const {buffer,port,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  const value=JSON.parse(port)
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.signs'),encode(value))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB','역',value.stations.map(s=>s.name).join(' ')||'없음')
}
