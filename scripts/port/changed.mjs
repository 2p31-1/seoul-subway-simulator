// 기준 커밋 뒤에 바뀐 웹 모듈마다 이식 파일이 함께 바뀌었는지, 어느 대조 사례가 그것을 읽는지 보인다.
//   node scripts/port/changed.mjs <기준 커밋> [끝 커밋, 기본 HEAD]
// 이식이 따라오지 않은 모듈이 있으면 1로 끝난다. 파일이 바뀌었는지만 보므로 값이 같은지는 대조 시험이 정한다.
import {execFileSync} from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'

const [base,head='HEAD']=process.argv.slice(2)
if(!base){console.error('사용법: changed.mjs <기준 커밋> [끝 커밋]');process.exit(2)}
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..')
const git=(...a)=>execFileSync('git',a,{cwd:root,encoding:'utf8'}).split('\n').filter(Boolean)
const files=dir=>fs.readdirSync(path.join(root,dir),{recursive:true}).map(f=>dir+'/'+f).filter(f=>fs.statSync(path.join(root,f)).isFile())
const read=f=>fs.readFileSync(path.join(root,f),'utf8')
const snake=s=>s.replace(/([a-z\d])([A-Z])/g,'$1_$2').replaceAll('-','_').toLowerCase()

const ports=files('native/metal/src').filter(f=>f.endsWith('.rs')).map(f=>[f,read(f)])
const cases=files('scripts/port/cases').filter(f=>f.endsWith('.mjs')).map(f=>[f.slice('scripts/port/cases/'.length,-4),read(f)])
const changed=new Map(git('diff','--name-status','--no-renames',base+'...'+head,'--','src','public/data','native/metal/src','scripts/port/cases').map(l=>{const [s,f]=l.split('\t');return [f,s]}))
// 이식 파일은 폴더와 이름이 웹과 같거나, 머리 주석에 웹 파일의 경로를 적는다.
const portsOf=web=>{
  const own='native/metal/src/port/'+path.dirname(web).slice(4)+'/'+snake(path.basename(web,'.ts'))
  return ports.filter(([f,s])=>f===own.replace('//','/')+'.rs'||f.startsWith(own.replace('//','/')+'/')||s.split('\n').some(l=>l.startsWith('//!')&&l.includes(web))).map(([f])=>f)
}
const casesOf=web=>cases.filter(([,s])=>s.includes(web)).map(([n])=>n)
let missing=0
const line=(mark,web,note)=>console.log(mark.padEnd(8),web.padEnd(40),note)
for(const web of [...changed.keys()].sort()){
  if(web.startsWith('src/')&&web.endsWith('.ts')){
    const to=portsOf(web),moved=to.filter(f=>changed.has(f)),by=casesOf(web)
    const proof=by.length?'사례 '+by.join(', '):'직접 읽는 사례 없음'
    if(moved.length)line('이식됨',web,proof)
    else{missing++;line(to.length?'확인':'없음',web,(to.length?to.map(f=>f.replace('native/metal/src/','')).join(', ')+'이 그대로다. ':'이식 파일이 없다. ')+proof)}
  }else if(web.endsWith('.json')||web.startsWith('public/data/')){
    const name=path.basename(web),stem=name.replace(/^seoul-|\.\w+$/g,'')
    const used=ports.some(([,s])=>s.includes(web))||ports.length&&read('native/metal/src/port/build.rs').includes(`source("${stem}")`)
    if(used)line('자료',web,'앱이 같은 파일을 읽는다. '+(casesOf(web).length?'사례 '+casesOf(web).join(', '):''))
    else{missing++;line('없음',web,'앱이 읽는 곳을 찾지 못했다')}
  }
}
if(missing)console.log(`\n이식을 확인해야 할 파일 ${missing}개`)
process.exit(missing?1:0)
