// Rust 이식의 장면 전체 대조. 방법과 형식은 docs/metal-parity/port-progress.md.
//   node scripts/port/coverage.mjs run [이름 또는 /정규식/ ...] [--jobs 2] [--out 폴더] [--native 폴더] [--fresh]
//   node scripts/port/coverage.mjs pick src/scene/way.ts [...]       모듈이 실제로 쓰이는 입력
//   node scripts/port/coverage.mjs gaps                              어떤 입력도 부르지 않는 함수
//   node scripts/port/coverage.mjs dump <입력> <모듈> -o 파일.pmd     웹 출력에서 그 모듈의 몫만
import fs from 'node:fs'
import path from 'node:path'
import {createHash} from 'node:crypto'
import {fork} from 'node:child_process'
import {fileURLToPath,pathToFileURL} from 'node:url'
import {bundleTrace,regions,root,scene} from './coverage-trace.mjs'
import {compare,digest,nativeDraws,packNative,passed,slice,webDraws} from './coverage-scene.mjs'
import {loadInputs} from './coverage-inputs.mjs'

const self=fileURLToPath(import.meta.url),args=process.argv.slice(2),flags={jobs:'2',out:path.join(root,'.cache/coverage'),native:''},rest=[]
for(let i=0;i<args.length;i++){
  const a=args[i]
  if(a==='-o')flags.file=args[++i]
  else if(a==='--fresh')flags.fresh=true
  else if(a.startsWith('--')){if(!Object.hasOwn(flags,a.slice(2)))throw Error('모르는 선택 인자 '+a);flags[a.slice(2)]=args[++i]}
  else rest.push(a)
}
const command=rest.shift(),results=path.join(flags.out,'results.jsonl'),table=path.join(flags.out,'functions.json'),called=path.join(flags.out,'functions.jsonl')
export const readResults=()=>fs.existsSync(results)?[...new Map(fs.readFileSync(results,'utf8').split('\n').filter(Boolean).map(l=>JSON.parse(l)).map(r=>[r.id,r])).values()]:[]
const choose=terms=>{
  // 중간에 멈춰도 모든 계통이 고르게 들어가도록 계통마다 한 곳씩 돌아가며 실행한다.
  // 손으로 더한 역은 지하역과 교량 다음에 넣는다.
  const turn=['hall1','bridge-1','surface1','platform-1','tunnel1','start-1','portal1'],rank=p=>{const i=turn.indexOf(p.place+p.dir);return p.place?i<0?turn.length:i:1.5}
  const all=loadInputs().map(p=>[rank(p),p]).sort((a,b)=>a[0]-b[0]).map(v=>v[1])
  if(!terms.length)return all
  return all.filter(p=>terms.some(t=>t.startsWith('/')?new RegExp(t.slice(1,-1)).test(p.id):p.id===t))
}

/** 입력에 딸린 Rust 출력(<폴더>/<입력>/*.pmd)을 웹과 비교한다. */
function check(web,id){
  const dir=path.join(flags.native,id),out={}
  if(!flags.native||!fs.existsSync(dir))return
  for(const f of fs.readdirSync(dir).filter(f=>f.endsWith('.pmd')).sort()){
    const {module,draws}=nativeDraws(fs.readFileSync(path.join(dir,f)))
    // 모듈 하나만 실행한 출력이면 웹에서도 그 모듈의 몫만 떼어 비교한다.
    for(const [name,r] of Object.entries(compare(module?slice(web,module):web,draws))){
      const old=out[name]
      if(!old)out[name]=r
      else{for(const k of ['exact','near','off','missing','extra','flags','unseen'])old[k]+=r[k];old.worst=Math.max(old.worst,r.worst);old.first??=r.first}
    }
  }
  return out
}

async function worker(){
  const inspector=await import('node:inspector/promises'),session=new inspector.Session()
  session.connect()
  await session.post('Profiler.enable')
  await session.post('Profiler.startPreciseCoverage',{callCount:true,detailed:false})
  const file=path.join(flags.out,'host.js'),source=fs.readFileSync(file,'utf8'),names=regions(source)
  const lines=[0];for(let i=source.indexOf('\n');i>=0;i=source.indexOf('\n',i+1))lines.push(i+1)
  const line=at=>{let a=0,b=lines.length;while(b-a>1){const m=a+b>>1;lines[m]<=at?a=m:b=m}return a}
  process.on('message',async input=>{
    const t=performance.now()
    let out
    try{
      const r=await scene(source,names,input,file),draws=webDraws(r.bytes,r.trace)
      const used=[]
      for(const s of (await session.post('Profiler.takePreciseCoverage')).result)if(s.url===file||s.url===pathToFileURL(file).href)for(const f of s.functions){
        const at=f.ranges[0].startOffset,module=names[line(at)]?.replace(/^\+/,'')
        if(module?.startsWith('src/'))used.push([at,module,f.functionName,f.ranges[0].count])
      }
      if(!used.length)throw Error('불린 함수 기록이 비어 있음')
      out={id:input.id,ms:Math.round(performance.now()-t),tally:r.tally,errors:r.errors,modules:digest(draws),native:check(draws,input.id),used}
    }catch(e){out={id:input.id,ms:Math.round(performance.now()-t),failed:String(e.stack??e)}}
    process.send(out)
  })
  process.send('ready')
}

/** 함수마다 부른 입력의 수와 처음 부른 입력. 같은 입력을 두 번 실행했으면 한 번만 센다. */
function tabulate(){
  const functions={},seen=new Set()
  if(fs.existsSync(called))for(const line of fs.readFileSync(called,'utf8').split('\n').filter(Boolean)){
    const {id,used}=JSON.parse(line);if(seen.has(id))continue;seen.add(id)
    for(const [at,module,name,count] of used){
      const f=functions[at]??={module,name,inputs:0,first:null}
      if(count){f.inputs++;f.first??=id}
    }
  }
  fs.writeFileSync(table,JSON.stringify(functions))
}

async function run(){
  fs.mkdirSync(flags.out,{recursive:true})
  await bundleTrace(path.join(flags.out,'host.js'))
  if(flags.fresh)for(const f of [results,table,called])fs.rmSync(f,{force:true})
  // 웹 코드나 수학 구현이 달라지면 앞의 결과는 쓸 수 없다.
  const bundle=createHash('sha1').update(fs.readFileSync(path.join(flags.out,'host.js'))).digest('hex').slice(0,12)
  const old=readResults(),stale=old.filter(r=>r.bundle!==bundle)
  if(stale.length){console.log(`묶음이 바뀌어 앞의 결과 ${old.length}개를 지움`);for(const f of [results,table,called])fs.rmSync(f,{force:true})}
  const done=new Set(readResults().filter(r=>!r.failed).map(r=>r.id)),explicit=rest.length>0
  const queue=choose(rest).filter(p=>explicit||!done.has(p.id)),total=queue.length
  let finished=0,bad=0
  const finish=({used,...r})=>{
    if(used)fs.appendFileSync(called,JSON.stringify({id:r.id,used})+'\n')
    fs.appendFileSync(results,JSON.stringify({bundle,...r})+'\n')
    if(r.failed||r.errors?.length)bad++
    const wrong=Object.entries(r.native??{}).filter(([,v])=>!passed(v))
    console.log(`${++finished}/${total} ${r.id} ${(r.ms/1000).toFixed(1)}초`+(r.failed?' 실패 '+r.failed.split('\n').slice(0,3).join(' | '):'')+(r.errors?.length?' 오류 '+r.errors.join(' | '):'')+
      (r.native?` Rust ${Object.keys(r.native).length}개 모듈 중 ${wrong.length}개 다름`:''))
  }
  // 문맥이 쌓여 메모리가 늘지 않도록 작업 프로세스를 12개마다 바꾼다.
  const lane=async()=>{
    while(queue.length)await new Promise(resolve=>{
      const child=fork(self,['worker','--out',flags.out,'--native',flags.native],{serialization:'advanced',execArgv:['--max-old-space-size=6000']})
      let left=12,now=null
      const next=()=>{if(!left--||!queue.length){child.kill();return}child.send(now=queue.shift())}
      child.on('message',m=>{if(m!=='ready'){now=null;finish(m)}next()})
      child.on('exit',(code,signal)=>{if(now)finish({id:now.id,ms:0,failed:`작업 프로세스가 끝남 ${code??signal}`});resolve()})
    })
  }
  await Promise.all(Array.from({length:+flags.jobs},lane))
  tabulate()
  console.log(`입력 ${finished}개, 실패하거나 오류가 있는 입력 ${bad}개`)
  if(bad)process.exitCode=1
}

if(command==='worker')await worker()
else if(command==='run')await run()
else if(command==='pick'){
  const list=readResults().filter(r=>r.modules)
  for(const m of rest){
    const hit=list.filter(r=>r.modules[m]).map(r=>({id:r.id,...r.modules[m],all:Object.values(r.modules).reduce((n,v)=>n+v.vertices+v.instances,0)}))
    // 지문이 서로 다른 입력만, 장면이 작은 것부터
    const seen=new Set(),short=hit.sort((a,b)=>a.all-b.all).filter(h=>!seen.has(h.hash)&&seen.add(h.hash))
    console.log(`${m}: 입력 ${hit.length}개, 서로 다른 출력 ${short.length}개`)
    for(const h of short.slice(0,12))console.log(`  ${h.id.padEnd(16)} 정점 ${h.vertices} 인스턴스 ${h.instances} 재질 ${h.materials}`)
  }
}else if(command==='gaps'){
  tabulate()
  const f=Object.values(JSON.parse(fs.readFileSync(table)))
  for(const [m,l] of Object.entries(Object.groupBy(f,x=>x.module)).sort()){
    const not=l.filter(x=>!x.inputs)
    if(not.length)console.log(`${m} ${l.length-not.length}/${l.length}: ${not.map(x=>x.name||'(이름 없음)').join(' ')}`)
  }
}else if(command==='dump'){
  const [id,module]=rest,[input]=choose([id])
  if(!input||!module||!flags.file)throw Error('dump <입력> <모듈> -o 파일.pmd')
  const file=await bundleTrace(path.join(flags.out,'host.js')),source=fs.readFileSync(file,'utf8')
  const r=await scene(source,regions(source),input,file),own=slice(webDraws(r.bytes,r.trace),module)
  if(!own.length)throw Error(`${id}에는 ${module}의 출력이 없음`)
  fs.writeFileSync(flags.file,packNative(own,input,module))
  console.log(`${flags.file}: 그리기 ${own.length}개`)
}else{console.error('run | pick | gaps | dump');process.exitCode=2}
