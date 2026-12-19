// Capture the same poses in the WebGL and Metal builds and compare them.
// node scripts/parity/run.mjs [--run id] [pose ids, prefix*, @tag]
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {copyFile,mkdir,readFile,rename,rm,stat,writeFile} from 'node:fs/promises'
import {relative,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {loadPoses,selectPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'
import {captureLive,captureNative} from './live.mjs'
import {absent,binary,cameraDelta,captureMetal,captureScene} from './metal.mjs'
import {compare,openComparer} from './compare.mjs'
import {writeGallery} from './gallery.mjs'

const help=`node scripts/parity/run.mjs [옵션] [포즈 id | 접두사* | @태그 ...]
  --run <id>       결과 폴더 이름 (기본: 날짜와 시각)
  --poses <파일>   포즈 목록 (기본: scripts/parity/poses.json)
  --camera <방식>  lens 웹에서 읽은 카메라 그대로 (기본) | web 이식한 수식 | native Metal 고유 시점
  --scene <엔진>   Rust 장면 대신 웹 장면 묶음을 Metal로 그림. chrome 캔버스 화소 포함 | node 화소 없이 빠르게
                   app 장면과 캔버스를 모두 앱이 만듦 (allow-jit 서명 필요) | native 이식한 장면
  --native         기본 창과 같은 앱 전체(이식한 운행·장면·UI)로 Metal 화면을 캡처
  --live           웹 코드로 도는 앱 전체로 캡처 (기능 web-oracle 필요)
  --before <run>   이전 결과의 Metal 화면과 나란히 연결하고 지표 변화를 출력
  --fresh          저장된 웹 화면을 쓰지 않고 다시 캡처
  --web-only       웹 화면만 캡처
  --list           포즈 목록만 출력
환경 변수: PARITY_OUT 결과 폴더, PARITY_WEB 웹 기준 주소, METAL_BIN 실행 파일, CHROME 브라우저`
const {values:o,positionals}=parseArgs({allowPositionals:true,options:{run:{type:'string'},poses:{type:'string'},camera:{type:'string',default:'lens'},
  before:{type:'string'},scene:{type:'string'},live:{type:'boolean'},native:{type:'boolean'},fresh:{type:'boolean'},'web-only':{type:'boolean'},list:{type:'boolean'},help:{type:'boolean',short:'h'}}})
if(o.help){console.log(help);process.exit()}
// The complete application, by either engine.
const whole=o.native?captureNative:o.live?captureLive:undefined
if(!['lens','web','native'].includes(o.camera))throw Error('--camera lens|web|native')
if(o.scene&&!['chrome','node','app','native'].includes(o.scene))throw Error('--scene chrome|node|app|native')
// The scene dump reads the same list in its own process.
if(o.poses)process.env.PARITY_POSES=resolve(o.poses)
const poses=selectPoses(await loadPoses(o.poses&&resolve(o.poses)),positionals)
if(o.list){for(const p of poses)console.log(p.id.padEnd(30),p.tags.join(' '));process.exit()}
const root=resolve(process.env.PARITY_OUT||'outputs/parity')
const web=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const id=o.run??new Date().toISOString().slice(0,19).replace(/[-:]/g,'').replace('T','-')
const out=root+'/'+id,cache=root+'/web-cache'
const exists=f=>stat(f).then(()=>true,()=>false)
if(!await exists(binary)&&!o['web-only'])throw Error('Metal 실행 파일이 없습니다: '+binary+'\nnative/metal 에서 cargo build --release --locked --target-dir target')
// The web image depends on the served build, the pose and the capture code.
const page=await fetch(web+'/').then(r=>{if(!r.ok)throw Error(r.status);return r.text()}).catch(e=>{throw Error('웹 기준 서버 '+web+' 응답 없음: '+e.message)})
const capture=await readFile(new URL('web.mjs',import.meta.url),'utf8')
const before=o.before&&JSON.parse(await readFile(root+'/'+o.before+'/results.json','utf8')).results
await mkdir(cache,{recursive:true});await mkdir(out,{recursive:true})
const git=(...a)=>{try{return execFileSync('git',a,{encoding:'utf8'}).trim()}catch{return ''}}
const info={id,web,camera:o.camera,scene:o.scene,live:o.live,native:o.native,revision:git('rev-parse','--short','HEAD')+(git('status','--porcelain','--','native','src')?'+변경':''),date:new Date().toISOString()}
const browser=await openBrowser(),comparer=await openComparer(browser)
// A partial rerun updates its poses and keeps the others in the gallery.
const previous=await readFile(out+'/results.json','utf8').then(s=>JSON.parse(s).results,()=>[])
const done=new Map(previous.map(r=>[r.pose.id,r]))
let failed=0
const average=k=>{const v=[...done.values()].flatMap(r=>r.metrics?[r.metrics[k]]:[]);return v.length?(v.reduce((a,b)=>a+b)/v.length).toFixed(3):'–'}
try{
  for(const pose of poses){
    const dir=out+'/'+pose.id,started=Date.now(),{tags,note,metal:extra,...look}=pose
    await mkdir(dir,{recursive:true})
    const row={pose,missing:[]}
    try{
      const key=cache+'/'+pose.id+'-'+createHash('sha256').update(JSON.stringify(look)).update(page).update(capture).digest('hex').slice(0,12)
      if(o.fresh||!await exists(key+'.json')){
        // Concurrent runs share this cache.
        const part=key+'.'+process.pid+'.jpg'
        const state=await captureWeb(browser,pose,part,web)
        await rename(part,key+'.jpg')
        await writeFile(key+'.json',JSON.stringify(state))
      }
      await copyFile(key+'.jpg',dir+'/web.jpg')
      row.web=JSON.parse(await readFile(key+'.json','utf8'));row.images=true
      if(row.web.errors.length)console.warn('  웹 오류',row.web.errors.join(' / ').slice(0,200))
      if(!o['web-only']){
        const nothing=whole?undefined:o.scene?pose.screen&&'screen:'+pose.screen:absent(pose)
        let png
        if(nothing)row.missing.push(nothing)
        else{
          png=dir+'/metal.png'
          row.metal=whole?await whole(pose,png):o.scene?await captureScene(pose,png,o.scene):await captureMetal(pose,png,o.camera,row.web.camera)
          row.missing.push(...row.metal.unsupported)
          if(!pose.world&&!o.scene&&!whole)row.model=cameraDelta(row.web.camera,row.metal.model)
          if(!o.scene&&!whole)row.used=cameraDelta(row.web.camera,row.metal.camera)
          // Aerial cameras also inherit differences in the terrain.
          if(row.model?.metres>(['drone','free','glide'].includes(pose.view)?3:.1))
            console.warn('  카메라 또는 열차 위치가 '+row.model.metres.toFixed(2)+' m 다릅니다.')
        }
        const metrics=await compare(comparer,{web:dir+'/web.jpg',metal:png,title:pose.id,notes:row.missing.join(' ')},dir)
        if(png){row.metrics=metrics;await rm(png)}
        const old=before?.find(r=>r.pose.id===pose.id)
        if(old?.metrics){
          row.before=relative(out,root+'/'+o.before+'/'+pose.id+'/metal.jpg')
          row.change={ssim:metrics.ssim-old.metrics.ssim,layout:metrics.layout-old.metrics.layout,deltaE:metrics.deltaE-old.metrics.deltaE}
        }
      }
    }catch(e){failed++;row.error=String(e.stderr||e.message).slice(0,400)}
    done.set(pose.id,row)
    const m=row.metrics,c=row.change,sign=v=>(v>=0?'+':'')+v.toFixed(3)
    console.log(pose.id.padEnd(28),row.error?'실패 '+row.error:m?`SSIM ${m.ssim.toFixed(3)} 구도 ${m.layout.toFixed(3)} ΔE ${m.deltaE.toFixed(1)}`+
      (c?` (${sign(c.ssim)} ${sign(c.layout)} ${sign(c.deltaE)})`:''):'',row.missing.join(' '),((Date.now()-started)/1000).toFixed(1)+'s')
    const order=new Map((await loadPoses(o.poses&&resolve(o.poses))).map((p,i)=>[p.id,i]))
    const results=[...done.values()].sort((a,b)=>(order.get(a.pose.id)??1e9)-(order.get(b.pose.id)??1e9))
    await writeFile(out+'/results.json',JSON.stringify({info,results},null,1))
    await writeGallery(out,results,info)
  }
}finally{await browser.close()}
console.log(`\n${poses.length-failed}/${poses.length} 완료 · 평균 SSIM ${average('ssim')} 구도 ${average('layout')} ΔE ${average('deltaE')}\n${out}/index.html`)
process.exitCode=failed?1:0
