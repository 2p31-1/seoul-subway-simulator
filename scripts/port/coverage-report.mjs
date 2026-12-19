// 이식 진행표(docs/metal-parity/port-progress.md)를 다시 쓴다.
//   node scripts/port/coverage-report.mjs [--results .cache/coverage] [--tests cargo-test.log] [--refs 'metal/p-*'] [--parts parts.json] [--print]
//   --tree 폴더  Rust 소스를 다른 작업 폴더에서 센다(시험 기록도 그 폴더의 것을 --tests로 준다). --note 글  표 앞에 적을 설명.
// --refs를 주면 아직 병합되지 않은 브랜치의 작성 상황도 센다. 시험 통과는 소스를 센 폴더의 것만 센다.
import fs from 'node:fs'
import path from 'node:path'
import {execFileSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {loadInputs} from './coverage-inputs.mjs'
import {passed} from './coverage-scene.mjs'
const root=fileURLToPath(new URL('../../',import.meta.url)),doc=root+'docs/metal-parity/port-progress.md'
const opt=name=>{const i=process.argv.indexOf('--'+name);return i<0?undefined:process.argv[i+1]}
const results=opt('results')??root+'.cache/coverage',tests=opt('tests')??path.join(results,'cargo-test.log'),refs=opt('refs'),tree=opt('tree')??root,note=opt('note')
const port='native/metal/src/port/'
const git=(...a)=>execFileSync('git',a,{cwd:root,encoding:'utf8',maxBuffer:1<<28})
const walk=d=>fs.readdirSync(d,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(path.join(d,e.name)):[path.join(d,e.name)])
const snake=s=>s.replace(/([a-z0-9])([A-Z])/g,'$1_$2').replaceAll('-','_').toLowerCase()
const codeLines=s=>s.split('\n').filter(l=>l.trim()&&!/^\s*(\/\/|\*|\/\*)/.test(l)).length

// 장면 묶음에 실제로 들어가는 웹 모듈이 이식 대상이다. 묶음이 없으면 폴더로 정한다.
const bundle=path.join(results,'host.js')
if(!fs.existsSync(bundle))throw Error('먼저 coverage.mjs run 으로 묶음을 만드세요: '+bundle)
const modules=[...new Set([...fs.readFileSync(bundle,'utf8').matchAll(/^\s*\/\/ (src\/\S+\.ts)$/gm)].map(m=>m[1]))].sort()
const read=new Map(modules.map(m=>[m,codeLines(fs.readFileSync(root+m,'utf8'))]))

/** Rust 파일 목록 → 웹 모듈의 상태. 폴더로 나눈 모듈은 폴더 전체를 센다. */
function survey(files,load){
  const out={}
  for(const m of modules){
    const base=m.slice(4,-3).split('/').map(snake).join('/'),own=files.filter(f=>f===port+base+'.rs'||f.startsWith(port+base+'/'))
    // index.ts는 train/index.rs나 폴더의 mod.rs로 옮긴다.
    if(!own.length&&base.endsWith('/index'))own.push(...files.filter(f=>f===port+base.replace(/index$/,'mod.rs')))
    let lines=0,todo=0,stub=true,checks=0
    for(const f of own){
      const s=load(f),n=codeLines(s)
      if(n===0)continue
      stub=false;lines+=n;checks+=[...s.matchAll(/\bcheck\(\s*"([^"]+)"/g)].filter(c=>c[1].split('/').map(snake).join('/')===base).length;todo+=(s.match(/\b(todo|unimplemented)!\s*\(/g)??[]).length
    }
    out[m]={lines:stub?0:lines,todo,checks}
  }
  return out
}
const here=survey(walk(path.join(tree,port)).map(f=>path.relative(tree,f)),f=>fs.readFileSync(path.join(tree,f),'utf8')),drafts={}
const blobs=new Map(),blob=h=>blobs.get(h)??blobs.set(h,git('cat-file','blob',h)).get(h)
if(refs)for(const ref of git('for-each-ref','--format=%(refname:short)','refs/heads/').split('\n').filter(r=>new RegExp('^'+refs.replaceAll('*','.*')+'$').test(r))){
  const tree=git('ls-tree','-r',ref,port).split('\n').filter(Boolean).map(l=>{const [info,f]=l.split('\t');return {f,hash:info.split(' ')[2]}})
  if(!tree.length)continue
  const hash=new Map(tree.map(t=>[t.f,t.hash]))
  for(const [m,r] of Object.entries(survey(tree.map(t=>t.f),f=>blob(hash.get(f)))))
    if(r.lines>(drafts[m]?.lines??0))drafts[m]=r
}

// cargo test 출력에서 모듈별 시험 결과를 센다. 웹과 비교하지 않는 시험도 있으므로 oracle::check를 부르는 모듈만 함수 대조로 친다.
const unit={};let compiled=null
if(fs.existsSync(tests)){
  const log=fs.readFileSync(tests,'utf8');compiled=/^test result:/m.test(log)
  for(const [,name,state] of log.matchAll(/^test (\S+)(?: - .*)? \.\.\. (ok|FAILED)/gm)){
    const p=name.split('::'),m=modules.filter(m=>{const b=m.slice(4,-3).split('/').map(snake);return b.every((v,i)=>p[i]===v)}).sort((a,b)=>b.length-a.length)[0]
    if(m){const u=unit[m]??={ok:0,bad:0};u[state==='ok'?'ok':'bad']++}
  }
}

const inputs=loadInputs(),known=new Set(inputs.map(p=>p.id)),file=path.join(results,'results.jsonl')
const runs=fs.existsSync(file)?[...new Map(fs.readFileSync(file,'utf8').split('\n').filter(Boolean).map(l=>JSON.parse(l)).map(r=>[r.id,r])).values()].filter(r=>known.has(r.id)):[]
const good=runs.filter(r=>!r.failed&&!r.errors?.length),output={},native={};let total=0
for(const r of good){
  for(const [m,v] of Object.entries(r.modules)){const o=output[m]??={inputs:0,size:0,hashes:new Set()};o.inputs++;o.size+=v.vertices+v.instances;o.hashes.add(v.hash);total+=v.vertices+v.instances}
  for(const [m,v] of Object.entries(r.native??{})){const n=native[m]??={inputs:0,ok:0,first:null};n.inputs++;if(passed(v))n.ok++;else n.first??=r.id+': '+(v.first??'')}
}
// 선로 칸만 따로 비교한 결과(coverage-parts.mjs). 장면 전체 대조가 아니므로 상태에는 넣지 않고 따로 적는다.
const partsFile=opt('parts')??path.join(results,'parts/parts.json'),parts=fs.existsSync(partsFile)?JSON.parse(fs.readFileSync(partsFile)):null
const calls={},functions=path.join(results,'functions.json')
if(fs.existsSync(functions))for(const f of Object.values(JSON.parse(fs.readFileSync(functions)))){const c=calls[f.module]??={all:0,used:0};c.all++;if(f.inputs)c.used++}

// 웹의 절반도 안 되는 길이면 일부만 옮긴 것으로 본다.
const partial=(m,r)=>r.lines<read.get(m)*.5
const rows=modules.map(m=>{
  const r=here[m],d=drafts[m],u=unit[m],n=native[m],o=output[m],c=calls[m]
  // 출력이 있는 모듈은 나오는 모든 입력에서 같아야 통과다.
  const checked=r.checks>0&&u?.ok>0&&!u.bad,verified=!!(n&&o&&n.ok===o.inputs)
  const state=verified?'대조 통과':n?`대조 ${n.ok}/${o?.inputs??n.inputs}`:r.lines?r.todo?`작성 중(todo ${r.todo})`:checked?'함수 대조':partial(m,r)?'일부':'옮김':d?.lines?`병합 전${d.todo?`(todo ${d.todo})`:partial(m,d)?'(일부)':''}`:'없음'
  return {m,web:read.get(m),lines:r.lines,todo:r.todo,draft:d?.lines??0,state,verified,checked:checked&&!r.todo,written:r.lines>0&&!r.todo&&!partial(m,r),drafted:(r.lines||d?.lines)>0,
    unit:u?`${u.ok}/${u.ok+u.bad}`:'',inputs:o?.inputs??0,kinds:o?.hashes.size??0,size:o?.size??0,calls:c,first:n?.first}
})
const lines=rows.reduce((n,r)=>n+r.web,0),pct=(a,b)=>b?(100*a/b).toFixed(1)+'%':'자료 없음'
const sum=(test,key)=>rows.filter(test).reduce((n,r)=>n+r[key],0)
const left=(name,test)=>`| ${name} | ${rows.filter(test).length}/${rows.length} | ${pct(lines-sum(test,'web'),lines)} | ${pct(total-sum(test,'size'),total)} |`
const used=Object.values(calls).reduce((n,c)=>n+c.used,0),all=Object.values(calls).reduce((n,c)=>n+c.all,0)
const groups=[['장면',m=>m.startsWith('src/scene/')],['열차',m=>m.startsWith('src/train/')],['운행 자료',m=>m.startsWith('src/seoul/')],['공통',m=>!/^src\/(scene|train|seoul)\//.test(m)]]
const table=`${note?note+'\n\n':''}${good.length}개 입력(전체 ${inputs.length}개)의 웹 장면 ${total.toLocaleString('en')}개(정점과 인스턴스의 합)를 기준으로 했다. 입력이 부른 함수는 ${used}/${all}개(${pct(used,all)})다.${runs.length>good.length?` 실행에 실패한 입력은 ${runs.length-good.length}개다.`:''}${compiled===false?' **이번 시험은 컴파일되지 않아 시험 열이 비어 있다.**':''}

| 기준 | 모듈 | 남은 JS(웹 코드 줄) | 남은 JS(장면 출력) |
|---|---:|---:|---:|
${left('장면 대조까지 통과',r=>r.verified)}
${left('함수 대조까지 통과',r=>r.verified||r.checked)}
${left('현재 소스에 옮겨짐(todo 없음)',r=>r.written)}
${refs?left('병합 전 브랜치까지 포함해 작성 시작',r=>r.drafted)+'\n':''}
`+groups.map(([name,test])=>`### ${name}

| 웹 모듈 | 상태 | 웹 줄 | Rust 줄 | 시험 | 나오는 입력(서로 다른 출력) | 출력 비중 | 불린 함수 |
|---|---|---:|---:|---:|---:|---:|---:|
`+rows.filter(r=>test(r.m)).map(r=>`| ${r.m.slice(4,-3)} | ${r.state} | ${r.web} | ${r.lines||(r.draft?`(${r.draft})`:'')} | ${r.unit} | ${r.inputs?`${r.inputs}(${r.kinds})`:''} | ${r.size?pct(r.size,total):''} | ${r.calls?`${r.calls.used}/${r.calls.all}`:''} |`).join('\n')).join('\n\n')+
  (rows.some(r=>r.first)?'\n\n### 처음 발견된 차이\n\n'+rows.filter(r=>r.first).map(r=>`- ${r.m}: ${r.first}`).join('\n'):'')
const partsTable=!parts?'':`

### 선로 칸만 따로 만든 대조

열차나 도시 없이 선로 칸 세 개(180 m)만 양쪽에서 만들어 비교했다. 입력 ${Object.keys(parts.results).length}곳의 결과이고, 숫자는 그리기에서 비교한 정점과 인스턴스의 수다. 재질의 텍스처 그림은 비교하지 않는다.

| 웹 모듈 | 같은 입력 | 비트 동일 | 끝자리 1 | 큰 차이 | 빠짐 | 남음 | 그림자·순서·재질 값 | 처음 발견된 차이 |
|---|---:|---:|---:|---:|---:|---:|---:|---|
`+Object.entries(parts.total).sort().map(([m,t])=>`| ${m.slice(4,-3)} | ${t.ok}/${t.parts} | ${t.exact} | ${t.near} | ${t.off} | ${t.missing} | ${t.extra} | ${t.flags} | ${(t.first??'').replaceAll('|','\\|').slice(0,160)} |`).join('\n')
if(process.argv.includes('--print'))console.log(table+partsTable)
else{
  const start='<!-- 여기부터 coverage-report.mjs가 쓴다 -->',end='<!-- 여기까지 -->',old=fs.readFileSync(doc,'utf8'),a=old.indexOf(start),b=old.indexOf(end)
  if(a<0||b<a)throw Error('진행표 표시를 찾지 못함: '+doc)
  fs.writeFileSync(doc,old.slice(0,a+start.length)+'\n\n'+table+partsTable+'\n\n'+old.slice(b))
  console.log(doc)
}
