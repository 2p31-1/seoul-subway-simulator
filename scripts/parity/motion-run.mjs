// Drive the shipped WebGL build and the ported scene through the same steps
// and compare every picture: SSIM, layout, colour, camera, and errors that
// come or go between two pictures.
//   node scripts/parity/motion-run.mjs <folder> [drive ...] [--fresh] [--paced] [--web-only] [--video] [--keep] [--list]
// The folder keeps the web pictures of a drive for the next run, and of the
// native ones those in the report unless --keep is given. --paced lets
// the native steps take as long as in the game instead of waiting for pieces.
import {createHash} from 'node:crypto'
import {spawn} from 'node:child_process'
import {createServer} from 'node:http'
import {mkdir,readFile,readdir,rename,rm,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {drives,loadDrives} from './motion-drives.mjs'
import {loadPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'

const {values:o,positionals:[folder,...ids]}=parseArgs({allowPositionals:true,options:{fresh:{type:'boolean'},paced:{type:'boolean'},
  'web-only':{type:'boolean'},video:{type:'boolean'},keep:{type:'boolean'},list:{type:'boolean'},drives:{type:'string'},port:{type:'string',default:'5501'}}})
if(o.list){for(const d of drives)console.log(d.id.padEnd(24),d.note);process.exit()}
if(!folder){console.error('motion-run.mjs <결과 폴더> [주행 ...] [--fresh] [--paced] [--web-only] [--video] [--keep] [--list]');process.exit(2)}
const out=resolve(folder),root=fileURLToPath(new URL('../../',import.meta.url))
const binary=process.env.MOTION_BIN||join(root,'native/metal/target/release/examples/motion')
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
await mkdir(out,{recursive:true})
const all=loadDrives()
for(const id of ids)if(!all.some(d=>d.id===id))throw Error('주행 없음 '+id)
const chosen=all.filter(d=>!ids.length||ids.includes(d.id))
// The pose list knows where the web trip has to begin.
const plain=join(out,'.poses.'+process.pid+'.json')
await writeFile(plain,JSON.stringify({defaults:{},poses:chosen.map(({fps,seconds,every,acts,steps,shake,hold,...p})=>p)}))
const poses=await loadPoses(plain).finally(()=>rm(plain))
const list=chosen.map((d,i)=>({...d,...poses[i]}))
const run=(command,args)=>new Promise((ok,no)=>{
  const child=spawn(command,args,{stdio:['ignore','ignore','pipe']});let text=''
  child.stderr.on('data',b=>text=(text+b).slice(-4000))
  child.on('error',no);child.on('close',code=>code?no(Error(text||command+' '+code)):ok())
})

/** Runs in the page, after arrange(). Every picture is sent as it is made. */
async function steps({drive,port}){
  const {sim:s,world:w}=window.__parity,rows=[],waiting=new Set()
  let now=1e7,ended=0
  // The river mirror reads this clock by itself.
  performance.now=()=>now
  // The four saloon cameras take turns. How often they did while the pose
  // was arranged depends on the time that took. Begin where motion.rs does.
  if(w.saloonMonitor)w.saloonMonitor.tile=9
  const surface=new OffscreenCanvas(...drive.size),x=surface.getContext('2d')
  const send=async(name,bitmap)=>{
    const c=new OffscreenCanvas(bitmap.width,bitmap.height);c.getContext('2d').drawImage(bitmap,0,0);bitmap.close()
    const body=await c.convertToBlob({type:'image/jpeg',quality:.95})
    const r=await fetch(`http://127.0.0.1:${port}/${name}`,{method:'POST',body})
    if(!r.ok)throw Error('저장 실패 '+name)
  }
  for(let i=1;i<=drive.steps;i++){
    for(const a of drive.acts)if(a.step===i){
      if(a.do==='ride')s.switchMode()
      else if(a.do==='door')s.useDoor()
      else if(a.do==='notch')s.setNotch(a.value)
      else throw Error('알 수 없는 조작 '+a.do)
    }
    if(w.flying)w.moveFlight(1/drive.fps,key=>drive.hold.includes(key))
    s.step(1/drive.fps)
    if(s.phase==='end')ended+=1/drive.fps
    now=1e7+i*1000/drive.fps
    w.render(now,ended)
    if(i%drive.every)continue
    x.drawImage(w.renderer.domElement,0,0)
    const job=send(String(i).padStart(5,'0')+'.jpg',surface.transferToImageBitmap()).finally(()=>waiting.delete(job))
    waiting.add(job)
    const e=w.camera.matrixWorld.elements
    rows.push({step:i,position:s.position,speed:s.speed,accel:s.accel,doors:s.doors,notch:s.notch,elapsed:s.elapsed,phase:s.phase,
      station:s.current.stop.name,eye:[e[12],e[13],e[14]],forward:[-e[8],-e[9],-e[10]],fov:w.camera.fov,near:w.camera.near,
      fog:w.scene.fog.density,pending:[...w.stations.values()].filter(s=>s.pending).length})
    if(waiting.size>=4)await Promise.race(waiting)
    // Let files that have arrived be decoded, as between two real frames.
    await new Promise(r=>setTimeout(r))
  }
  await Promise.all(waiting)
  return rows
}

async function web(browser,drive,dir){
  await mkdir(dir,{recursive:true})
  const server=createServer(async(q,r)=>{
    const head={'access-control-allow-origin':'*','access-control-allow-headers':'*'},name=q.url.slice(1)
    if(q.method!=='POST'||!/^\d{5}\.jpg$/.test(name)){r.writeHead(q.method==='OPTIONS'?204:404,head).end();return}
    const parts=[];for await(const b of q)parts.push(b)
    await writeFile(join(dir,name),Buffer.concat(parts));r.writeHead(204,head).end()
  })
  await new Promise((ok,no)=>server.once('error',no).listen(Number(o.port),'127.0.0.1',ok))
  let rows
  // captureWeb() arranges the pose and then takes a screenshot. Drive there.
  const stepping={newContext:async options=>{
    const context=await browser.newContext(options),open=context.newPage.bind(context)
    context.newPage=async()=>{
      const page=await open(),shoot=page.screenshot.bind(page),init=page.addInitScript.bind(page)
      page.addInitScript=(f,arg)=>init(f,{...arg,prefs:{...arg.prefs,shake:drive.shake}})
      page.screenshot=async options=>{
        await page.evaluate(()=>{window.__name=f=>f})
        rows=await page.evaluate(steps,{drive,port:Number(o.port)})
        return shoot(options)
      }
      return page
    }
    return context
  }}
  try{
    const {errors}=await captureWeb(stepping,drive,join(dir,'last.jpg'),base)
    if(errors.length)console.error(drive.id,'웹 오류',errors.join(' / ').slice(0,300))
  }finally{server.close()}
  await writeFile(join(dir,'web.jsonl'),rows.map(r=>JSON.stringify(r)).join('\n')+'\n')
}

const lines=async f=>(await readFile(f,'utf8')).trim().split('\n').map(l=>JSON.parse(l))
const low=(a,q)=>a.toSorted((x,y)=>x-y)[Math.floor((a.length-1)*q)]
const mean=a=>a.reduce((x,y)=>x+y,0)/a.length

/** Put both states side by side and pick the pictures worth a look. */
function judge(drive,a,b){
  const far=(u,v)=>Math.hypot(...u.map((x,i)=>x-v[i]))
  const rows=b.map((n,i)=>{
    const w=a[i]
    return {...n,t:n.step/drive.fps,web:w,apart:far(w.eye,n.eye),turned:far(w.forward,n.forward),
      same:w.phase===n.phase&&w.notch===n.notch&&w.station===n.station,
      state:Math.max(Math.abs(w.position-n.position),Math.abs(w.speed-n.speed),Math.abs(w.doors-n.doors),Math.abs(w.fov-n.fov),Math.abs(w.near-n.near),Math.abs(w.fog-n.fog))}
  })
  const ssim=rows.map(r=>r.ssim),usual=low(ssim,.5)
  // A picture stands out if it is bad, much worse than its neighbours, or
  // if an error appears in or leaves a 16 px block.
  const odd=rows.filter((r,i)=>r.ssim<.98||r.ssim<usual-.01||r.jump&&Math.abs(r.jump[0])>24&&r.jumped>3||!r.same||r.apart>1e-3||r.state>1e-6)
  return {id:drive.id,note:drive.note,frames:rows.length,ssim:{mean:mean(ssim),p5:low(ssim,.05),min:Math.min(...ssim)},
    layout:{mean:mean(rows.map(r=>r.layout)),min:Math.min(...rows.map(r=>r.layout))},
    deltaE:{mean:mean(rows.map(r=>r.deltaE)),max:Math.max(...rows.map(r=>r.deltaE))},
    jump:Math.max(...rows.map(r=>Math.abs(r.jump?.[0]??0))),apart:Math.max(...rows.map(r=>r.apart)),state:Math.max(...rows.map(r=>r.state)),
    odd:odd.length,rows}
}

const name5=step=>String(step).padStart(5,'0')+'.jpg'
/** The pictures with the lowest similarity, the largest changes, and some for a first look. */
const worst=r=>[...new Set([...[...r.rows].sort((a,b)=>a.ssim-b.ssim).slice(0,4),
  ...[...r.rows].sort((a,b)=>Math.abs(b.jump?.[0]??0)-Math.abs(a.jump?.[0]??0)).slice(0,6),
  ...[.1,.3,.5,.7,.9].map(q=>r.rows[Math.floor((r.rows.length-1)*q)])])]

function chart(r){
  const w=1040,h=120,end=r.rows.at(-1).t
  const panel=(title,f,lo,hi,mark)=>{
    const y=v=>h-8-(Math.min(hi,Math.max(lo,v))-lo)/(hi-lo)*(h-30)
    const points=r.rows.map(p=>(p.t/end*(w-60)+50).toFixed(1)+','+y(f(p)).toFixed(1)).join(' ')
    const rule=mark===undefined?'':`<line x1="50" x2="${w-10}" y1="${y(mark)}" y2="${y(mark)}" stroke="#c9cdd3" stroke-dasharray="4 3"/>`
    return `<svg width="${w}" height="${h}" role="img" aria-label="${title}"><text x="50" y="14">${title}</text><text x="4" y="30">${hi}</text><text x="4" y="${h-8}">${lo}</text>${rule}<polyline points="${points}" fill="none" stroke="#2a6fdb" stroke-width="1.5"/></svg>`
  }
  return panel('SSIM',p=>p.ssim,.9,1,.98)+panel('ΔE',p=>p.deltaE,0,5)+panel('한 블록 오차의 변화 (밝기 0~255)',p=>Math.abs(p.jump?.[0]??0),0,80,24)+
    panel('속도 km/h',p=>p.speed*3.6,0,100)+panel('문 열림',p=>p.doors,0,1)
}

async function report(results){
  const f=(v,n=4)=>v.toFixed(n)
  const head='| 주행 | 장수 | SSIM 평균 | 하위 5% | 최저 | 구도 최저 | ΔE 평균 | ΔE 최대 | 블록 변화 최대 | 시점 차이 m | 표시 |'
  const table=[head,head.replace(/[^|]+/g,' --- '),...results.map(r=>`| ${r.id} | ${r.frames} | ${f(r.ssim.mean)} | ${f(r.ssim.p5)} | ${f(r.ssim.min)} | ${f(r.layout.min)} | ${f(r.deltaE.mean,2)} | ${f(r.deltaE.max,2)} | ${f(r.jump,0)} | ${r.apart.toExponential(1)} | ${r.odd} |`)].join('\n')
  await writeFile(join(out,o.paced?'summary-paced.md':'summary.md'),table+'\n')
  const name=o.paced?'paced':'native'
  await writeFile(join(out,o.paced?'paced.html':'index.html'),`<!doctype html><html lang="ko"><meta charset="utf-8"><title>주행 비교</title><style>body{font:14px sans-serif;margin:24px;color:#1c2430}svg{display:block;font-size:12px}img{width:516px}figure{margin:8px 0}</style><h1>주행 비교</h1><pre>${table}</pre>`+
    results.map(r=>`<h2>${r.id}</h2><p>${r.note}</p>${chart(r)}`+worst(r).map(p=>{
      const n=name5(p.step)
      return `<figure><img loading="lazy" src="${r.id}/web/${n}"> <img loading="lazy" src="${r.id}/${name}/${n}"><figcaption>${p.t.toFixed(2)}초 SSIM ${f(p.ssim)} ΔE ${f(p.deltaE,2)} 블록 변화 ${p.jump?.join(', ')??''}</figcaption></figure>`
    }).join('')).join(''))
  console.log(table)
}

const results=[];let failed=0,browser
try{
  for(const drive of list){
    const dir=join(out,drive.id),pictures=join(dir,'web')
    try{
      const page=await fetch(base+'/').then(r=>r.text())
      const key=createHash('sha256').update(JSON.stringify(drive)).update(page).update(steps.toString()).digest('hex')
      const known=await readFile(join(dir,'web.key'),'utf8').catch(()=>'')
      let started=Date.now()
      if(o.fresh||known!==key){
        await rm(dir,{recursive:true,force:true})
        await web(browser??=await openBrowser(),drive,pictures+'.part')
        await rename(pictures+'.part',pictures);await writeFile(join(dir,'web.key'),key)
        console.error(drive.id,'웹',((Date.now()-started)/1000).toFixed(0)+'초')
      }
      if(o['web-only'])continue
      started=Date.now()
      const input=join(dir,'drive.json'),native=join(dir,o.paced?'paced':'native')
      await rm(native,{recursive:true,force:true})
      await writeFile(input,JSON.stringify(drive))
      await run(binary,[input,pictures,native,...(o.paced?['--paced']:[])])
      console.error(drive.id,'네이티브',((Date.now()-started)/1000).toFixed(0)+'초')
      const r=judge(drive,await lines(join(pictures,'web.jsonl')),await lines(join(native,'native.jsonl')))
      await writeFile(join(dir,(o.paced?'paced':'native')+'.json'),JSON.stringify(r))
      results.push(r)
      for(const p of r.rows.filter(p=>!p.same||p.state>1e-6).slice(0,3))console.error(drive.id,p.t.toFixed(2)+'초 상태가 다름',p.state,p.phase,p.web.phase)
      if(o.video)await run('ffmpeg',['-y','-loglevel','error',...['web',o.paced?'paced':'native'].flatMap(n=>['-framerate',String(drive.fps/drive.every),'-pattern_type','glob','-i',join(dir,n,'0*.jpg')]),
        '-filter_complex','[0]scale=960:-2[a];[1]scale=960:-2[b];[a][b]hstack','-c:v','libx264','-crf','24','-pix_fmt','yuv420p',join(dir,(o.paced?'paced':'native')+'.mp4')])
      // A run makes some hundred megabytes. Keep the pictures in the report.
      if(!o.keep){
        const shown=new Set(worst(r).map(p=>name5(p.step)))
        for(const f of await readdir(native))if(f.endsWith('.jpg')&&!shown.has(f))await rm(join(native,f))
      }
    }catch(e){failed++;console.error(drive.id,'실패',String(e.stack||e).slice(0,1500))}
  }
}finally{await browser?.close()}
if(results.length){
  // Earlier runs of other drives stay in the report.
  const known=await Promise.all(all.map(d=>results.find(r=>r.id===d.id)??readFile(join(out,d.id,(o.paced?'paced':'native')+'.json'),'utf8').then(JSON.parse,()=>{})))
  await report(known.filter(Boolean))
}
process.exitCode=failed?1:0
