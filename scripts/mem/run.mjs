// 앱에서 노선을 바꿔 가며 메모리를 나누어 잰다. 창 없이, 소리 없이 실행한다. macOS 전용.
//   node scripts/mem/run.mjs <기록.jsonl> [K3:335 K7:729 ...] [선택]
//   --app <실행 파일>       기본값 native/metal/target/release/seoul-metal
//   --collect full|hint|turn|none 노선마다 전체 수거(기본) / JSGarbageCollect / JSGarbageCollect와 실행 고리 / 아무것도 하지 않음
//   --bundle <묶음.js>      앱에 든 묶음 대신 실행할 파일(js/host/build.mjs --live로 만든다)
// 결과 표는 scripts/mem/table.mjs로 본다.
import {execFileSync,spawnSync} from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {fileURLToPath} from 'node:url'

const here=fileURLToPath(new URL('.',import.meta.url))
const args=process.argv.slice(2)
const option=(name,fallback)=>{const i=args.indexOf('--'+name);return i<0?fallback:args.splice(i,2)[1]}
const app=path.resolve(option('app',here+'../../native/metal/target/release/seoul-metal'))
const mode=option('collect','full'),js=option('bundle')
const [file,...list]=args
const collect={full:'js memory.collect()',hint:'js memory.hint()',turn:'js memory.hint();memory.turn(0.3)',none:''}[mode]
if(!file||collect===undefined)throw Error('사용법: node scripts/mem/run.mjs <기록.jsonl> [노선:역 ...] [--app 파일] [--collect full|hint|turn|none] [--bundle 파일]')
const trips=(list.length?list:['K3:335','K7:729','K1:135','K3:335']).map(t=>t.split(':'))

// 캔버스와 떼어낸 노드는 120프레임마다 정리한다. 수거 → 정리 → 수거 → 정리를 거친 값을 적는다.
const play=[`js globalThis.s=()=>game.current.sim`,
  `js globalThis.go=(line,dir,code)=>{document.querySelector('#pause-layer [data-act=exit]')?.click();game.depart(line,dir,code,'ride')}`,
  `js memory.report('시작 화면')`]
trips.forEach(([line,station],i)=>{
  const name=`${line} ${i+1}`
  play.push(`js go('${line}',1,'${station}')`,`until game.current?.stage==='on'&&s().course.line.code==='${line}'`,
    'run 2',`js memory.mark('${name}')`,'run 0.1',collect,'run 2.1',collect,'run 2.1',`js memory.note('${name}')`,'key KeyP')
})
play.push('print game.errors.length')

const folder=fs.mkdtempSync(path.join(os.tmpdir(),'seoul-mem-'))
try{
  const probe=path.join(folder,'probe.dylib'),script=path.join(folder,'trips.txt')
  execFileSync('clang',['-O1','-fobjc-arc','-fvisibility=hidden','-Wall','-dynamiclib','-framework','Foundation','-framework','Metal',
    '-framework','JavaScriptCore',here+'probe.m','-o',probe],{stdio:'inherit'})
  // JIT 권한이 없으면 장면을 여는 데 10배 이상 걸린다. 사본에만 서명한다.
  const rights=path.join(folder,'rights.plist'),copy=path.join(folder,'app')
  fs.writeFileSync(rights,'<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>com.apple.security.cs.allow-jit</key><true/><key>com.apple.security.get-task-allow</key><true/></dict></plist>')
  fs.copyFileSync(app,copy)
  execFileSync('codesign',['-f','-s','-','--entitlements',rights,copy],{stdio:'ignore'})
  fs.writeFileSync(script,play.join('\n')+'\n')
  fs.rmSync(file,{force:true})
  const env={...process.env,MEM_LOG:path.resolve(file),MEM_PRELUDE:here+'watch.js',DYLD_INSERT_LIBRARIES:probe}
  if(js)env.MEM_BUNDLE=path.resolve(js)
  const out=spawnSync(copy,['--live','--mute','--size','1440x810','--play',script],{env,encoding:'utf8',stdio:['ignore','pipe','inherit']})
  process.stdout.write(out.stdout??'')
  if(out.status||!out.stdout.includes('game.errors.length = 0'))throw Error('실행 실패 '+(out.signal??out.status))
}finally{fs.rmSync(folder,{recursive:true,force:true})}
