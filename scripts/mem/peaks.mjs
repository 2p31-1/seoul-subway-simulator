// node scripts/mem/peaks.mjs <기록.jsonl> [견줄 기록.jsonl] [--at 초]: MEM_EVERY로 적은 기록에서 발자국이 가장 컸던 때와
// 마지막을 항목별로 보여 준다. 기록이 둘이면 뒤 - 앞의 차이가 큰 Metal 자원도 적는다. --at이면 최대 대신 그 시각을 본다.
import {readFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
const {values:o,positionals:files}=parseArgs({allowPositionals:true,options:{at:{type:'string'}}})
if(!files.length||files.length>2)throw Error('사용법: node scripts/mem/peaks.mjs <기록.jsonl> [견줄 기록.jsonl] [--at 초]')
const mb=n=>(n/1e6).toFixed(0)
const sum=(r,want)=>Object.entries(r.metal.live).reduce((n,[k,v])=>want(k)?[n[0]+v[0],n[1]+v[1]]:n,[0,0])
// <mach/vm_statistics.h>의 번호. 1~11은 malloc, 100은 IOAccelerator, 240은 앱이 직접 받은 큰 블록(src/pages.rs).
const tags=(r,want)=>Object.entries(r.process.tags).reduce((n,[t,v])=>want(+t)?n+v:n,0)
const heap=t=>t>=1&&t<=11
const items={
  '시각(초)':r=>r.seconds.toFixed(1),'발자국':r=>mb(r.process.footprint),
  'malloc 사용':r=>mb(r.process.malloc.used),'malloc 보유':r=>mb(tags(r,heap)),
  '큰 블록':r=>mb(tags(r,t=>t===240)),'GPU 영역':r=>mb(tags(r,t=>t===100)),'그 밖의 영역':r=>mb(tags(r,t=>!heap(t)&&t!==240&&t!==100)),
  'Metal 할당':r=>mb(r.metal.allocated),
  '버퍼(개)':r=>{const [n,b]=sum(r,k=>k.startsWith('buffer'));return `${mb(b)} (${n})`},
  '텍스처(개)':r=>{const [n,b]=sum(r,k=>k.startsWith('texture'));return `${mb(b)} (${n})`},
}
const runs=files.map(f=>{
  const rows=readFileSync(f,'utf8').trim().split('\n').map(l=>JSON.parse(l))
  const top=o.at?rows.find(r=>r.seconds>=+o.at)??rows.at(-1):rows.reduce((a,r)=>r.process.footprint>a.process.footprint?r:a)
  return {f,top,last:rows.at(-1),peak:rows.at(-1).process.peak}
})
const cells=runs.flatMap(r=>[r.top,r.last])
console.log(`| MB | ${runs.flatMap(r=>[(o.at?'그때 ':'최대 ')+r.f.split('/').at(-1),'마지막']).join(' | ')} |\n|---|${cells.map(()=>'---:|').join('')}`)
for(const [name,f] of Object.entries(items))console.log(`| ${name} | ${cells.map(f).join(' | ')} |`)
console.log(`\n기록 사이에 지나간 것까지 센 최대 발자국: ${runs.map(r=>mb(r.peak)).join(' / ')} MB`)
const show=(title,a,b)=>{
  const names=new Set([...Object.keys(a),...Object.keys(b)])
  const list=[...names].map(k=>[k,(b[k]?.[0]??0)-(a[k]?.[0]??0),(b[k]?.[1]??0)-(a[k]?.[1]??0)]).filter(l=>l[1]||l[2])
  console.log('\n'+title)
  for(const [k,n,v] of list.sort((x,y)=>Math.abs(y[2])-Math.abs(x[2])).slice(0,30))console.log(`  ${(v/1e6).toFixed(1).padStart(8)} MB ${String(n).padStart(6)}개  ${k}`)
}
if(runs.length===2){
  show('최대일 때의 차이(뒤 - 앞)',runs[0].top.metal.live,runs[1].top.metal.live)
  show('마지막의 차이(뒤 - 앞)',runs[0].last.metal.live,runs[1].last.metal.live)
}else show('최대일 때의 Metal 자원',{},runs[0].top.metal.live)
