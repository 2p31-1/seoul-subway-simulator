// node scripts/mem/table.mjs <기록.jsonl> [--metal 이름]: 구간마다 나눈 메모리를 표로 보여 준다.
import {readFileSync} from 'node:fs'
const file=process.argv[2]
if(!file)throw Error('사용법: node scripts/mem/table.mjs <기록.jsonl> [--metal 구간 이름]')
const rows=readFileSync(file,'utf8').trim().split('\n').map(JSON.parse)
const mb=n=>(n/2**20).toFixed(0)
// <mach/vm_statistics.h>의 번호. 53은 JavaScriptCore의 할당자, 63~65는 그 힙과 기계어다.
const web=['53','63','64','65']
const sum=(r,list)=>list.reduce((n,t)=>n+(r.process.tags[t]??0),0)
const malloc=r=>Object.entries(r.process.tags).reduce((n,[t,v])=>n+(+t>=1&&+t<=11?v:0),0)
const lines=rows.map(r=>{
  const {live}=r.metal
  let buffers=0,textures=0
  for(const k in live)if(k.startsWith('buffer'))buffers+=live[k][0];else textures+=live[k][0]
  return [r.label,mb(r.process.rss),mb(r.process.footprint),mb(r.process.peak),mb(r.js.heapSize),mb(r.js.extraMemorySize),r.js.objectCount,mb(sum(r,web)),
    mb(r.process.malloc.used),mb(malloc(r)),mb(r.metal.allocated),buffers,textures]
})
console.log('| 구간 | RSS | 발자국 | 최대 | JS 힙 | 그중 배열 | JS 객체 | JS 할당자 | malloc 사용 | malloc 보유 | Metal | 버퍼 수 | 텍스처 수 |')
console.log('|'+' --- |'.repeat(13))
for(const l of lines)console.log('| '+l.join(' | ')+' |')
for(const r of rows)if(r.extra?.alive){
  console.log('\n'+r.label)
  for(const a of r.extra.alive){
    const {name,geometries,instances,...one}=a
    console.log(`  ${name}: ${Object.keys(one).filter(k=>one[k]).join(' ')||'(없음)'}  형상 ${geometries} 인스턴스 ${instances}`)
  }
  if(r.extra.packer)console.log('  '+JSON.stringify(r.extra.packer))
}
const at=process.argv.indexOf('--metal')
if(at>0){
  const r=rows.findLast(r=>r.label===process.argv[at+1])
  if(!r)throw Error('없는 구간: '+process.argv[at+1])
  console.log('\nMetal '+r.label)
  for(const [k,[n,b]] of Object.entries(r.metal.live).sort((a,b)=>b[1][1]-a[1][1]).slice(0,25))console.log(`  ${mb(b)} MB  ${n}개  ${k}`)
}
