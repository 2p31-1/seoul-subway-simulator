// 웹 장면에서 한 모듈이 만든 인스턴스와 꼭짓점이 Rust 장면에 모두 있는지 순서와 상관없이 찾는다.
//   node scripts/port/coverage.mjs dump K3a-s335 src/scene/oksu-station.ts -o web.pmd
//   node scripts/port/coverage-find.mjs web.pmd <world-scene 출력>/K3a-s335/world.pmd
// coverage.mjs의 표는 재질과 크기가 같은 그리기를 순서대로 짝지으므로, 순서만 다른 것도 값이 다르다고 센다.
// 여기서는 재질 이름, 도형의 꼭짓점 수, 값의 비트가 같은 것을 하나씩 지워 가며 찾는다. 그리기 순서와
// 색인(삼각형), Rust에만 있는 것은 보지 않는다.
import fs from 'node:fs'
import {nativeDraws} from './coverage-scene.mjs'
const [web,native]=process.argv.slice(2)
if(!native){console.error('coverage-find.mjs <웹.pmd> <Rust.pmd>');process.exit(2)}
const read=file=>nativeDraws(fs.readFileSync(file)).draws
function* rows(d){
  if(d.instances){for(let i=0;i<d.instances.length;i+=15)yield d.instances.subarray(i,i+15);return}
  const list=Object.entries(d.shape.attributes).sort(([a],[b])=>a<b?-1:1).map(v=>v[1])
  for(let i=0,n=d.shape.attributes.position.data.length/3;i<n;i++)yield list.flatMap(a=>[...a.data.subarray(i*a.size,(i+1)*a.size)])
}
const corners=d=>d.shape.attributes.position.data.length/3
// 웹은 보이지 않는 재질의 값을 보내지 않아 이름이 '(숨김)'이다. 그때는 이름을 보지 않는다.
const hidden='(숨김)'
const tag=(d,name)=>name+'|'+(d.instances?corners(d):'mesh')+'|'
const bits=r=>Buffer.from(Float32Array.from(r).buffer).toString('latin1')
const left=new Map(),near=new Map()
const add=k=>left.set(k,(left.get(k)??0)+1)
const wanted=read(web),tags=new Set(wanted.map(d=>tag(d,d.key)))
for(const d of read(native)){
  const names=[d.key,hidden].map(n=>tag(d,n)).filter(t=>tags.has(t))
  if(names.length)for(const r of rows(d)){
    const b=bits(r)
    for(const t of names)add(t+b)
    if(!d.instances)continue
    const k=d.key+[...r.subarray(9,12)].map(v=>v.toFixed(1));near.has(k)||near.set(k,r)
  }
}
const round=r=>[...r].map(v=>+v.toPrecision(7)).join(' ')
let all=0,lost=0
const found={}
for(const d of wanted)for(const r of rows(d)){
  all++
  const k=tag(d,d.key)+bits(r),n=left.get(k)??0
  if(n){left.set(k,n-1);continue}
  lost++
  const s=found[tag(d,d.key)]??={count:0,lines:[]}
  if(s.count++<3){
    s.lines.push('웹   '+round(r))
    const other=d.instances&&near.get(d.key+[...r.subarray(9,12)].map(v=>v.toFixed(1)))
    if(other)s.lines.push('Rust '+round(other))
  }
}
console.log(`웹 ${all}개 중 Rust에 없는 것 ${lost}개`)
for(const [k,s] of Object.entries(found))console.log(`  ${k.slice(0,-1)} ${s.count}개\n    ${s.lines.join('\n    ')}`)
process.exitCode=lost?1:0
