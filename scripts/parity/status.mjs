// Rewrite the metric table of docs/metal-parity/status.md from gallery results.
// node scripts/parity/status.mjs baseline cycle-1 cycle-2 ...
// node scripts/parity/status.mjs --block app cycle-2-app ...   (runs made with --scene app)
import {readFile,writeFile} from 'node:fs/promises'
import {resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const names=process.argv.slice(2)
const block=names[0]==='--block'?':'+names.splice(0,2)[1]:''
if(!names.length)throw Error('결과 폴더 이름을 오래된 순서로 지정하세요.')
const root=resolve(process.env.PARITY_OUT||'outputs/parity')
const file=fileURLToPath(new URL('../../docs/metal-parity/status.md',import.meta.url))
const runs=await Promise.all(names.map(async n=>({name:n,...JSON.parse(await readFile(root+'/'+n+'/results.json','utf8'))})))
const first=runs[0],last=runs.at(-1),byId=run=>new Map(run.results.map(r=>[r.pose.id,r]))
const maps=runs.map(byId)
// Compare only the same scene: an edited pose or another web image starts a new series.
const settings=p=>{const {tags,note,...rest}=p;return JSON.stringify(Object.entries(rest).sort(([a],[b])=>a<b?-1:1))}
const same=(a,b)=>a&&b&&settings(a.pose)===settings(b.pose)&&JSON.stringify(a.web?.camera)===JSON.stringify(b.web?.camera)
const average=(rows,k)=>rows.length?(rows.reduce((s,r)=>s+r.metrics[k],0)/rows.length):NaN
const shared=[...maps.at(-1).keys()].filter(id=>maps.every(m=>m.get(id)?.metrics&&same(m.get(id),maps.at(-1).get(id))))
const lines=[`공통 포즈 ${shared.length}개의 평균`,'','| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |','| --- | --- | ---: | ---: | ---: | ---: |']
runs.forEach((run,i)=>{
  const rows=shared.map(id=>maps[i].get(id))
  lines.push(`| ${run.name} | ${run.info.revision} | ${run.results.filter(r=>r.metrics).length} | ${['ssim','layout'].map(k=>average(rows,k).toFixed(3)).join(' | ')} | ${average(rows,'deltaE').toFixed(2)} |`)
})
lines.push('',`포즈별 값은 ${last.name}`+(runs.length>1?`, 괄호는 ${first.name} 대비 변화다. \`새\`는 처음 측정했거나 포즈를 고쳐 비교할 수 없는 항목이다.`:'이다.'),'',
  '| 포즈 | SSIM | 구도 | ΔE | 미구현·오류 |','| --- | --- | --- | --- | --- |')
for(const r of last.results){
  const old=maps[0].get(r.pose.id),base=same(old,r)&&old.metrics
  const cell=(k,n)=>{
    if(!r.metrics)return '–'
    if(!base)return r.metrics[k].toFixed(n)+' (새)'
    const d=r.metrics[k]-base[k]
    return r.metrics[k].toFixed(n)+(Math.abs(d)<.5*10**-n?'':` (${d>0?'+':''}${d.toFixed(n)})`)
  }
  lines.push(`| ${r.pose.id} | ${cell('ssim',3)} | ${cell('layout',3)} | ${cell('deltaE',1)} | ${[...r.missing,r.error?'실행 실패':''].filter(Boolean).join(' ')} |`)
}
const text=await readFile(file,'utf8'),[start,end]=[`<!-- metrics${block} -->`,`<!-- /metrics${block} -->`]
const a=text.indexOf(start),b=text.indexOf(end)
if(a<0||b<a)throw Error('status.md에 표 위치 표시가 없습니다.')
await writeFile(file,text.slice(0,a+start.length)+'\n'+lines.join('\n')+'\n'+text.slice(b))
console.log(lines.slice(0,4+runs.length).join('\n'))
