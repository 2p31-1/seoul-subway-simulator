// 선로 칸과 역을 38개 계통의 모든 기준 위치에서 웹과 Rust로 만들어 비교한다.
//   1. node scripts/port/coverage-parts.mjs cases  <폴더> [/정규식/]   노선과 칸을 <폴더>/<이름>.case 로 쓴다
//   2. PORT_PARTS=<폴더> PORT_DUMP=<폴더> cargo test --features oracle --test coverage -- --ignored    Rust가 <폴더>/<이름>/<부품>.pmd 를 쓴다
//   3. node scripts/port/coverage-parts.mjs compare <폴더> [/정규식/] [동시 실행 수]  웹에서 같은 부품을 만들어 비교하고 parts.json을 쓴다
import fs from 'node:fs'
import path from 'node:path'
import {fork} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {loadInputs} from './coverage-inputs.mjs'
import {bundleTrace,mathFile,open,part,regions} from './coverage-trace.mjs'
import {compare,nativeDraws,passed,webDraws} from './coverage-scene.mjs'

const [command,dir,filter,jobs='1']=process.argv.slice(2)
if(!['cases','compare'].includes(command)||!dir){console.error('coverage-parts.mjs cases|compare <폴더> [/정규식/] [동시 실행 수]');process.exit(2)}
const chosen=loadInputs().filter(p=>!filter||new RegExp(filter.slice(1,-1)).test(p.id))

if(command==='cases'){
  fs.mkdirSync(dir,{recursive:true})
  // 노선은 Rust와 같은 수학으로 만들어야 한다. oracle.mjs와 같은 순서로 환경을 갖춘다.
  process.env.PORT_MATH_WASM??=mathFile()
  const {useChromeMath}=await import('./chrome-math.mjs')
  useChromeMath()
  const {place,fetchFiles}=await import('./coverage-inputs.mjs'),{encode}=await import('./encode.mjs')
  fetchFiles()
  const {junction}=await import('./cases/scene/seongsu-roads.mjs')
  for(const p of chosen){
    const {from,course,input,d}=await place(p.id),cell=Math.floor(d/60)
    const cells=[cell-1,cell,cell+1].map(i=>[i*60,(i+1)*60]),station=course.nearest(d).index
    fs.writeFileSync(path.join(dir,p.id+'.case'),encode({id:p.id,route:p.route,from,dir:p.dir,cells,station,input:{...input,roads:await junction(p.route)}}))
    fs.writeFileSync(path.join(dir,p.id+'.json'),JSON.stringify({route:p.route,from,dir:p.dir,cells,station}))
  }
  console.log(`사례 ${chosen.length}개`)
}else if(process.send){
  // 나눠 받은 입력을 비교해 결과를 부모에게 보낸다.
  const file=path.join(dir,'host.js'),source=fs.readFileSync(file,'utf8'),names=regions(source)
  let box,used=0
  process.on('message',async id=>{
    const folder=path.join(dir,id),request=JSON.parse(fs.readFileSync(folder+'.json')),out={}
    for(const f of fs.readdirSync(folder).filter(f=>f.endsWith('.pmd')).sort()){
      // 문맥을 오래 쓰면 지난 부품의 기록이 쌓인다.
      if(!box||used++%20===0)box=open(source,names,file)
      const kind=f.slice(0,-4),{bytes,trace}=await part(box,{...request,part:kind})
      out[kind]=compare(webDraws(bytes,trace),nativeDraws(fs.readFileSync(path.join(folder,f))).draws)
    }
    process.send({id,out})
  })
  process.send(null)
}else{
  await bundleTrace(path.join(dir,'host.js'),{parts:true})
  const made=chosen.map(p=>p.id).filter(id=>fs.existsSync(path.join(dir,id))),queue=[...made],results={},total={}
  await Promise.all(Array.from({length:+jobs},()=>new Promise((resolve,reject)=>{
    const child=fork(fileURLToPath(import.meta.url),process.argv.slice(2))
    child.on('message',m=>{
      if(m)for(const [kind,r] of Object.entries(m.out)){
        results[m.id+' '+kind]=r
        const wrong=Object.entries(r).filter(([,v])=>!passed(v))
        if(wrong.length)console.log(`${m.id} ${kind}: ${wrong.map(([o,v])=>`${o} (${v.first})`).slice(0,4).join('; ')}`)
      }
      if(queue.length)child.send(queue.shift());else child.disconnect()
    })
    child.on('exit',code=>code?reject(Error('비교 프로세스가 끝남 '+code)):resolve())
  })))
  let bad=0
  for(const id of made)for(const [key,r] of Object.entries(results).filter(([k])=>k.split(' ')[0]===id)){
    if(Object.values(r).some(v=>!passed(v)))bad++
    for(const [m,v] of Object.entries(r)){
      const t=total[m]??={parts:0,ok:0,exact:0,near:0,off:0,missing:0,extra:0,flags:0,unseen:0,first:null}
      t.parts++;if(passed(v))t.ok++;else t.first??=key+': '+v.first
      for(const k of ['exact','near','off','missing','extra','flags','unseen'])t[k]+=v[k]
    }
  }
  const count=Object.keys(results).length,absent=chosen.filter(p=>fs.existsSync(path.join(dir,p.id+'.case'))&&!made.includes(p.id)).map(p=>p.id)
  fs.writeFileSync(path.join(dir,'parts.json'),JSON.stringify({total,results,absent}))
  console.table(Object.fromEntries(Object.entries(total).sort().map(([m,{first,...t}])=>[m,t])))
  console.log(`부품 ${count}개 중 다른 것 ${bad}개, Rust 출력이 없는 입력 ${absent.length}개 ${absent.join(' ')}`)
  if(bad||absent.length||!count)process.exitCode=1
}
