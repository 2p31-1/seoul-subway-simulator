// JavaScript 없는 경로의 성능을 재고 표로 모은다. 창과 소리를 쓰지 않는다.
// node scripts/perf/native.mjs 폴더 [--binary 실행파일] [--repeat 3] [--frames 600] [frame|pieces|open ...] [--at "K3 옥수 1"]...
// 실행 파일은 native/metal/src/render/web/examples/perf-native.rs다.
import {spawnSync} from 'node:child_process'
import {mkdirSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'

const root=fileURLToPath(new URL('../../',import.meta.url))
const {values:o,positionals:[out,...what]}=parseArgs({allowPositionals:true,options:{
  binary:{type:'string',default:join(root,'native/metal/target/release/examples/perf-native')},
  repeat:{type:'string',default:'1'},frames:{type:'string',default:'600'},metres:{type:'string',default:'3000'},
  at:{type:'string',multiple:true,default:['K3 옥수 1']},option:{type:'string',multiple:true,default:[]}}})
if(!out){console.error('결과 폴더가 필요합니다.');process.exit(1)}
mkdirSync(out,{recursive:true})
const rows=[]
for(const at of o.at)for(const kind of what.length?what:['open','frame','pieces'])for(let k=0;k<+o.repeat;k++){
  const number={frame:[o.frames],pieces:[o.metres],open:[]}[kind]
  const options=o.option.flatMap(v=>v.split(' '))
  const r=spawnSync('/usr/bin/time',['-l',o.binary,kind,...at.split(' '),...number,...options],{encoding:'utf8',maxBuffer:1e8,timeout:1.2e6})
  const memory=+(/(\d+)\s+peak memory footprint/.exec(r.stderr)?.[1]??0)/1e6
  if(r.status){console.error(r.stdout,r.stderr);process.exit(1)}
  const lines=r.stdout.split('\n').filter(l=>l[0]==='{').map(l=>JSON.parse(l))
  rows.push({at,kind,k,memory,lines})
  console.log(`== ${at} ${kind} ${k+1}: 부하 ${lines.find(l=>l.run)?.load}, 최대 메모리 ${memory.toFixed(0)} MB`)
}
writeFileSync(join(out,'results.json'),JSON.stringify({date:new Date().toISOString(),rows},null,1))

// 되풀이한 실행의 중앙값끼리 견줄 수 있게 실행마다 한 칸을 준다.
const tables=[]
const names=f=>[...new Set(rows.flatMap(r=>r.lines.flatMap(f)))]
const table=(title,list,cell)=>{
  const used=rows.filter(r=>list.some(n=>cell(r,n)))
  if(used.length)tables.push(`## ${title}\n\n| 항목 | ${used.map(r=>`${r.at} #${r.k+1}`).join(' | ')} |\n|---|${used.map(()=>'---:|').join('')}\n`+
    list.map(n=>`| ${n} | ${used.map(r=>cell(r,n)??'-').join(' | ')} |`).join('\n')+'\n')
}
const q=v=>`${v.p50.toFixed(2)} / ${v.p95.toFixed(2)} / ${v.max.toFixed(1)}`
table('한 번 드는 시간: 벽시계 (모든 스레드의 CPU) ms',names(l=>l.step??[]),(r,n)=>{const l=r.lines.find(l=>l.step===n);return l&&`${l.wall.toFixed(0)} (${l.cpu.toFixed(0)})`})
for(const [c,t] of [['cpu','이 스레드의 CPU ms'],['wall','벽시계 ms'],['minstr','백만 명령어'],['mcycles','백만 사이클'],['allocs','할당 횟수']])
  table(`${t}: 중앙값 / 95% / 최대`,names(l=>l.series??[]),(r,n)=>{const l=r.lines.find(l=>l.series===n);return l&&q(l[c])})
table('GPU ms: 10% / 중앙값 / 95%',names(l=>l.gpu??[]),(r,n)=>{const l=r.lines.find(l=>l.gpu===n);return l&&`${l.ms.p10.toFixed(2)} / ${l.ms.p50.toFixed(2)} / ${l.ms.p95.toFixed(2)} (${l.n})`})
table('상태',names(l=>l.state??[]),(r,n)=>{const l=r.lines.find(l=>l.state===n);return l&&`그리기 ${l.draws}, 삼각형 ${(l.triangles/1e6).toFixed(2)}백만, ${l.speed} km/h, 새 파이프라인 ${l.new_pipelines}, 부하 ${l.load.join('→')}`})
const slow=rows.flatMap(r=>r.lines.filter(l=>l.slow).map(l=>`| ${r.at} ${l.slow} | ${l.first[1].toFixed(2)} | ${l.best[1].toFixed(2)} | ${l.best[2].toFixed(1)} |`))
if(slow.length)tables.push('## 가장 느린 조각\n\n| 조각 | 처음 CPU ms | 다시 CPU ms | 백만 명령어 |\n|---|---:|---:|---:|\n'+slow.join('\n')+'\n')
writeFileSync(join(out,'summary.md'),tables.join('\n'))
console.log(tables.join('\n'))
