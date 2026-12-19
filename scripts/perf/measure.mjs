// 웹 장면 렌더러의 시간과 메모리를 화면 밖에서 잰다. 창과 소리를 쓰지 않는다.
// 다른 작업이 돌면 값이 커지므로 실행 앞뒤의 부하를 결과에 함께 남긴다.
import {execFile} from 'node:child_process'
import {copyFile,mkdir,rm,writeFile} from 'node:fs/promises'
import {loadavg,cpus,tmpdir} from 'node:os'
import {basename,dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs,promisify} from 'node:util'
import {loadPoses,selectPoses} from '../parity/poses.mjs'

const run=promisify(execFile),root=fileURLToPath(new URL('../../',import.meta.url))
const {values:o,positionals}=parseArgs({allowPositionals:true,options:{
  binary:{type:'string',default:join(root,'native/metal/target/release/seoul-metal')},
  out:{type:'string'},frames:{type:'string',default:'300'},repeat:{type:'string',default:'1'},
  cold:{type:'boolean'},size:{type:'string'},help:{type:'boolean',short:'h'}}})
if(o.help||!o.out||!positionals.length){
  console.log(`사용법: node scripts/perf/measure.mjs --out 폴더 [--binary 실행파일] [--frames 300] [--repeat 1] [--size 1440x810] [--cold] 포즈...
--cold  실행 파일을 새 이름으로 복사해 Metal 셰이더 캐시가 없는 첫 실행을 잰다.
결과: 폴더/results.json, 폴더/summary.md`)
  process.exit(o.help?0:1)
}

/** 실행 파일이 찍는 '이름 중앙값 a ms 95% b ms' 줄을 읽는다. */
export function parse(text){
  const out={once:{},series:{}}
  for(const line of text.split('\n')){
    const m=/^\s*(.+?) 중앙값 ([\d.]+)(?: ms)?(?:\s+95% ([\d.]+))?(?:\D*?\s10% ([\d.]+))?(?:\s+최대 ([\d.]+))?/.exec(line)
    if(m){out.series[m[1].trim()]={median:+m[2],p95:m[3]===undefined?undefined:+m[3],p10:m[4]===undefined?undefined:+m[4],max:m[5]===undefined?undefined:+m[5]};continue}
    for(const [,name,value] of line.matchAll(/(장면 만들기|장면 올리기|첫 화면|번역|컴파일|파이프라인|그리기|삼각형|프로그램) (\d+)/g))out.once[name]=+value
    const memory=/(\d+)\s+(maximum resident set size|peak memory footprint|instructions retired)/.exec(line)
    if(memory?.[2]==='instructions retired')out.once['명령어(백만)']=Math.round(memory[1]/1e6)
    else if(memory)out.once[memory[2]==='peak memory footprint'?'메모리 최대(MB)':'상주 최대(MB)']=Math.round(memory[1]/1e6)
  }
  return out
}

await mkdir(o.out,{recursive:true})
const poses=selectPoses(await loadPoses(),positionals),rows=[]
for(const pose of poses)for(let i=0;i<+o.repeat;i++){
  const input=join(tmpdir(),`perf-${process.pid}.json`)
  let binary=resolve(o.binary)
  // 그리는 크기는 포즈가 정한다. --size만 바꾸면 같은 크기로 그린 뒤 늘린다.
  if(o.size)pose.size=o.size.split('x').map(Number)
  await writeFile(input,JSON.stringify(pose))
  if(o.cold){
    // 캐시는 실행 파일 이름마다 따로 있다. 옆에 복사해야 자료 폴더를 찾는다.
    const fresh=join(dirname(binary),`${basename(binary)}-cold-${process.pid}-${rows.length}`)
    await copyFile(binary,fresh);binary=fresh
    // 서명 이름이 같으면 이름을 바꿔 복사해도 앞 실행의 캐시를 쓴다.
    await run('codesign',['--force','--sign','-','--timestamp=none','--identifier',basename(fresh),'--entitlements',join(root,'native/metal/jit.entitlements'),fresh])
  }
  const before=loadavg()[0]
  try{
    const {stdout,stderr}=await run('/usr/bin/time',['-l',binary,'--scene',input,'--capture',join(o.out,pose.id+'.png'),
      '--size',pose.size.join('x'),'--frames',o.frames,'--headless','--mute'],{timeout:900000,maxBuffer:1e7})
    const row={pose:pose.id,cold:!!o.cold,load:[before,loadavg()[0]].map(v=>+v.toFixed(1)),...parse(stdout+'\n'+stderr),log:stdout,notes:stderr}
    rows.push(row)
    const s=row.series
    console.log(pose.id,`부하 ${row.load.join('→')}`,`첫 화면 ${row.once['첫 화면']} ms`,`완료 ${s['GPU 완료까지']?.median}`,`GPU ${s['GPU = 전체 구간']?.median??'-'}`,`기록 ${s['CPU 기록']?.median}`,`갱신 ${s['장면 갱신']?.median}`)
  }finally{
    await rm(input,{force:true})
    if(o.cold)await rm(binary,{force:true})
  }
}
await writeFile(join(o.out,'results.json'),JSON.stringify({date:new Date().toISOString(),cores:cpus().length,cpu:cpus()[0].model,frames:+o.frames,rows},null,1))
const names=[...new Set(rows.flatMap(r=>Object.keys(r.series)))],once=[...new Set(rows.flatMap(r=>Object.keys(r.once)))]
const table=(title,keys,cell)=>[`## ${title}`,'',`| 항목 | ${rows.map(r=>r.pose).join(' | ')} |`,`|---|${rows.map(()=>'---:').join('|')}|`,
  ...keys.map(k=>`| ${k} | ${rows.map(r=>cell(r,k)).join(' | ')} |`),''].join('\n')
await writeFile(join(o.out,'summary.md'),[`# 성능 측정 (${cpus()[0].model}, ${o.frames}프레임)`,'',
  table('한 번 드는 값',['부하',...once],(r,k)=>k==='부하'?r.load.join('→'):r.once[k]??'-'),
  table('프레임마다(중앙값 / 95% / 10% / 최대)',names,(r,k)=>r.series[k]?`${r.series[k].median}${r.series[k].p95===undefined?'':' / '+r.series[k].p95}${r.series[k].p10===undefined?'':' / '+r.series[k].p10}${r.series[k].max===undefined?'':' / '+r.series[k].max}`:'-')].join('\n'))
