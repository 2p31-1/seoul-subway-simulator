// Drive the shipped WebGL build and the ported scene through the same steps
// and compare every picture: SSIM, layout, colour, camera, and errors that
// come or go between two pictures.
//   node scripts/parity/motion-run.mjs <folder> [drive ...] [--fresh] [--paced] [--exact] [--web-only] [--video] [--keep] [--list]
// The folder keeps the web pictures of a drive for the next run, and of the
// native ones those in the report unless --keep is given. --paced lets
// the native steps take as long as in the game instead of waiting for pieces.
// --exact keeps the web pictures as PNG (about 2 MB each): JPEG alone lowers
// the SSIM of a blurred picture below 0.98.
// A name ending in * takes all that begin so. Without a name all drives run,
// but those with the panels (app-) only with --app. No drive begins while
// the file named by MOTION_HOLD exists.
// The drives with fingers (phone-) run by name. They need a web build with
// the phone controls at PARITY_WEB.
import {spawn} from 'node:child_process'
import {createHash} from 'node:crypto'
import {existsSync} from 'node:fs'
import {createServer} from 'node:http'
import {mkdir,readFile,readdir,rename,rm,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {drives,loadDrives} from './motion-drives.mjs'
import {binary as game} from './metal.mjs'
import {loadPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'

const {values:o,positionals:[folder,...ids]}=parseArgs({allowPositionals:true,options:{fresh:{type:'boolean'},app:{type:'boolean'},paced:{type:'boolean'},
  'web-only':{type:'boolean'},exact:{type:'boolean'},video:{type:'boolean'},keep:{type:'boolean'},list:{type:'boolean'},drives:{type:'string'},port:{type:'string',default:'5501'}}})
if(o.list){for(const d of drives)console.log(d.id.padEnd(24),d.note);process.exit()}
if(!folder){console.error('motion-run.mjs <결과 폴더> [주행 ...] [--fresh] [--paced] [--exact] [--web-only] [--video] [--keep] [--list]');process.exit(2)}
const out=resolve(folder),root=fileURLToPath(new URL('../../',import.meta.url))
const binary=process.env.MOTION_BIN||join(root,'native/metal/target/release/examples/motion')
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
await mkdir(out,{recursive:true})
const all=loadDrives()
const named=(d,id)=>id.endsWith('*')?d.id.startsWith(id.slice(0,-1)):d.id===id
for(const id of ids)if(!all.some(d=>named(d,id)))throw Error('주행 없음 '+id)
const chosen=all.filter(d=>ids.length?ids.some(id=>named(d,id)):!!d.app===!!o.app&&!d.insets)
// The pose list knows where the web trip has to begin.
const plain=join(out,'.poses.'+process.pid+'.json')
await writeFile(plain,JSON.stringify({defaults:{},poses:chosen.map(({fps,seconds,every,acts,steps,shake,hold,app,insets,scale,...p})=>p)}))
const poses=await loadPoses(plain).finally(()=>rm(plain))
const list=chosen.map((d,i)=>({...d,...poses[i],...(o.exact&&!d.app?{exact:true}:{})}))
const hold=async()=>{while(process.env.MOTION_HOLD&&existsSync(process.env.MOTION_HOLD))await new Promise(r=>setTimeout(r,5000))}
const run=(command,args)=>new Promise((ok,no)=>{
  const child=spawn(command,args,{stdio:['ignore','pipe','pipe']});let text='',said=''
  child.stderr.on('data',b=>text=(text+b).slice(-4000))
  child.stdout?.on('data',b=>said+=b)
  child.on('error',no);child.on('close',code=>code?no(Error(text||command+' '+code)):ok(said))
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

/** Runs in the page before its own scripts. From begin() on, timers, frames
 * and CSS animations follow the steps of the drive. */
function clockwork(){
  const real={set:window.setTimeout.bind(window),clear:window.clearTimeout.bind(window),
    frame:window.requestAnimationFrame.bind(window),drop:window.cancelAnimationFrame.bind(window)}
  let on=false,now=1e7,id=1e9,jobs=new Map(),born=new Map()
  window.setTimeout=(f,ms=0,...a)=>{
    if(!on)return real.set(f,ms,...a)
    jobs.set(++id,{at:now+Math.max(0,ms),f:()=>f(...a)});return id
  }
  window.clearTimeout=i=>{jobs.delete(i)||real.clear(i)}
  window.requestAnimationFrame=f=>{
    if(!on)return real.frame(f)
    jobs.set(++id,{frame:true,f});return id
  }
  window.cancelAnimationFrame=i=>{jobs.delete(i)||real.drop(i)}
  const key=(type,code)=>window.dispatchEvent(new KeyboardEvent(type,{code,key:code,bubbles:true,cancelable:true}))
  const move=()=>{
    document.documentElement.getBoundingClientRect()
    const alive=new Map()
    for(const a of document.getAnimations()){
      const start=born.get(a)??now
      alive.set(a,start);a.pause()
      const age=now-start,end=a.effect.getComputedTiming().endTime
      if(age>=end)a.finish();else a.currentTime=age
    }
    born=alive
  }
  const shown=()=>new Promise(r=>real.frame(()=>real.frame(r)))
  const state=step=>{
    const g=window.__parity,s=g.sim
    return {step,position:s.position,speed:s.speed,doors:s.doors,notch:s.notch,elapsed:s.elapsed,phase:s.phase,station:s.current.stop.name,stage:g.stage,view:g.world.mode}
  }
  window.__clockwork={
    async begin(tile){
      const g=window.__parity,m=g.world.saloonMonitor
      on=true;performance.now=()=>now
      if(m){m.tile=tile;m.last=-1e9}
      g.resume();g.frame(now);move()
      await shown()
    },
    async run(from,to,fps,acts){
      for(let i=from;i<=to;i++){
        for(const a of acts)if(a.step===i){
          if(a.press||a.down)key('keydown',a.press??a.down)
          if(a.press||a.up)key('keyup',a.press??a.up)
        }
        // Timers run at their own time. One may start another one.
        const next=1e7+i*1000/fps
        for(;;){
          const due=[...jobs].filter(([,j])=>j.at<=next).sort((a,b)=>a[1].at-b[1].at)[0]
          if(!due)break
          jobs.delete(due[0]);now=Math.max(now,due[1].at);due[1].f()
        }
        now=next
        for(const [n,j] of [...jobs].filter(([,j])=>j.frame))if(jobs.delete(n))j.f(now)
        move()
        // Let files that have arrived be decoded, as between two real frames.
        await new Promise(r=>real.set(r))
      }
      await shown()
      return state(to)
    }
  }
}
/** Fingers of a phone. Where an act names an element the page tells the
 * place, and the application is touched at the same one. */
async function hand(page,insets){
  const cdp=await page.context().newCDPSession(page),list=[]
  await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:Object.fromEntries(['top','right','bottom','left'].map((k,i)=>[k,insets[i]]))})
  let from,at
  const touch=async(step,kind)=>{
    await cdp.send('Input.dispatchTouchEvent',{type:{down:'touchStart',move:'touchMove',up:'touchEnd'}[kind],touchPoints:kind==='up'?[]:[{x:at[0],y:at[1],id:1}]})
    list.push({step,kind,x:at[0],y:at[1]})
  }
  return {list,async act(a){
    const what=a.tap??a.grab
    if(what){
      const box=await page.locator(what).boundingBox()
      if(!box)throw Error('누를 것이 보이지 않음 '+what)
      from=at=[box.x+box.width/2,box.y+box.height*(a.part??.5)].map(v=>Math.round(v*10)/10)
      await touch(a.step,'down')
    }
    if(a.pull){at=[from[0]+a.pull[0],from[1]+a.pull[1]];await touch(a.step,'move')}
    if(a.tap||a.lift)await touch(a.step,'up')
    // The click comes after the touch, from another process.
    await page.waitForTimeout(80)
  }}
}
/** Runs in the page with clockwork(). A finger that was quick in the time of
 * the drive is quick for the page. The guide to the home screen stays away,
 * which an app has not. */
function quickly(){
  localStorage.setItem('seoul:install-guide:v1','1')
  Object.defineProperty(Event.prototype,'timeStamp',{get:()=>performance.now()})
}
/** The pictures of the whole page, with its panels. */
async function film(page,shoot,drive,dir,fingers){
  const rows=[]
  // The application has then drawn as many monitor pictures (see play()).
  await page.evaluate(()=>window.__clockwork.begin(17))
  for(let i=0;i<drive.steps;i+=drive.every){
    const to=Math.min(drive.steps,i+drive.every)
    let from=i+1,row
    const run=async to=>{
      row=await page.evaluate(([from,to,fps,acts])=>window.__clockwork.run(from,to,fps,acts),[from,to,drive.fps,drive.acts]);from=to+1
    }
    for(const a of drive.acts.filter(a=>fingers&&a.step>i&&a.step<=to)){
      if(a.step>from)await run(a.step-1)
      await fingers.act(a)
    }
    await run(to)
    rows.push(row)
    await shoot({path:join(dir,String(to).padStart(5,'0')+'.jpg'),type:'jpeg',quality:95,animations:'allow'})
  }
  return rows
}

/** Where the mouse lies during a drive: on the scene, clear of the panels. */
const rest=({size:[w,h]})=>[Math.round(w/2),Math.round(h*.37)]

/** Drive the application without its window through the same steps. */
async function play(drive,out){
  await mkdir(out,{recursive:true})
  const look=join(out,'pose.json'),list=join(out,'drive.play')
  await writeFile(look,JSON.stringify({...drive,station:drive.code}))
  // While the game pauses its clock catches up with the one of the pose.
  // The web page was last touched by a click, which hides the ring of the focus.
  const script=[['depart',drive.route,drive.dir,drive.from.name,'drive',drive.vehicle??''].join(' ').trim(),'pose '+look,'key KeyP','run 4','key KeyP',...(drive.insets?[]:['click '+rest(drive).join(' ')]),'go']
  const touches=drive.insets?JSON.parse(await readFile(join(out,'../web/touches.json'),'utf8')):[]
  let at=0
  const to=step=>{if(step>at)script.push('run '+((step-at)/drive.fps).toFixed(6));at=step}
  for(let i=0;i<drive.steps;i+=drive.every){
    const end=Math.min(drive.steps,i+drive.every)
    for(const a of drive.acts.filter(a=>a.step>i&&a.step<=end)){
      to(a.step-1)
      if(a.press||a.down)script.push('down '+(a.press??a.down))
      if(a.press||a.up)script.push('up '+(a.press??a.up))
      for(const t of touches.filter(t=>t.step===a.step))script.push(`point ${t.kind} ${t.x} ${t.y}`)
    }
    // shot makes a step by itself.
    to(end-1);at=end
    script.push('shot '+join(out,String(end).padStart(5,'0')+'.png'),'print position speed doors notch elapsed phase station stage view')
  }
  await writeFile(list,script.join('\n')+'\n')
  const prefs={muted:true,quality:'high',light:'real',time:drive.time,weather:drive.weather,shake:drive.shake,assist:false,
    terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false}
  const said=await run(game,['--native','--mute','--hz',String(drive.fps),'--size',drive.size.join('x'),
    ...(drive.insets?['--insets',drive.insets.join(','),'--scale',String(drive.scale)]:[]),'--wall',String(Date.parse(drive.date+'T12:00:00+09:00')),
    '--prefs',JSON.stringify(prefs),'--play',list])
  await writeFile(join(out,'play.log'),said)
  const rows=[]
  for(const [,name,value] of said.matchAll(/^(\w+) = (.*)$/gm)){
    if(name==='position')rows.push({})
    rows.at(-1)[name]=['phase','stage','view'].includes(name)?value.toLowerCase():name==='station'?value:Number(value)
  }
  return rows
}

async function web(browser,drive,dir){
  await mkdir(dir,{recursive:true})
  const server=createServer(async(q,r)=>{
    const head={'access-control-allow-origin':'*','access-control-allow-headers':'*'},name=q.url.slice(1)
    if(q.method!=='POST'||!/^\d{5}\.jpg$/.test(name)){r.writeHead(q.method==='OPTIONS'?204:404,head).end();return}
    const parts=[];for await(const b of q)parts.push(b)
    await writeFile(join(dir,drive.exact?name.replace('jpg','png'):name),Buffer.concat(parts));r.writeHead(204,head).end()
  })
  // Pictures of the whole page are taken from outside.
  if(!drive.app)await new Promise((ok,no)=>server.once('error',no).listen(Number(o.port),'127.0.0.1',ok))
  let rows
  // captureWeb() arranges the pose and then takes a screenshot. Drive there.
  const stepping={newContext:async options=>{
    // The game has no reduced motion of its own to follow.
    const phone=drive.insets&&{deviceScaleFactor:drive.scale,isMobile:true,hasTouch:true}
    const context=await browser.newContext(drive.app?{...options,...phone,reducedMotion:'no-preference'}:options),open=context.newPage.bind(context)
    context.newPage=async()=>{
      const page=await open(),shoot=page.screenshot.bind(page),init=page.addInitScript.bind(page)
      page.addInitScript=(f,arg)=>init(f,{...arg,prefs:{...arg.prefs,shake:drive.shake}})
      if(drive.app)await init(clockwork)
      let fingers
      if(drive.insets){
        await init(quickly)
        fingers=await hand(page,drive.insets)
      }
      page.screenshot=async options=>{
        if(drive.app){
          if(!fingers)await page.mouse.move(...rest(drive))
          rows=await film(page,shoot,drive,dir,fingers)
          if(fingers)await writeFile(join(dir,'touches.json'),JSON.stringify(fingers.list))
          return shoot(options)
        }
        await page.evaluate(exact=>{
          window.__name=f=>f
          if(!exact)return
          const make=OffscreenCanvas.prototype.convertToBlob
          OffscreenCanvas.prototype.convertToBlob=function(){return make.call(this,{type:'image/png'})}
        },!!drive.exact)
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
    // The replay prints three decimals.
    if(drive.app)return {...n,t:n.step/drive.fps,web:w,apart:0,
      same:['phase','notch','station','stage','view'].every(k=>w[k]===n[k]),
      state:Math.max(0,...['position','speed','doors','elapsed'].map(k=>Math.abs(w[k]*(k==='speed'?3.6:1)-n[k])-.0006))}
    return {...n,t:n.step/drive.fps,web:w,apart:far(w.eye,n.eye),turned:far(w.forward,n.forward),
      same:w.phase===n.phase&&w.notch===n.notch&&w.station===n.station,
      state:Math.max(Math.abs(w.position-n.position),Math.abs(w.speed-n.speed),Math.abs(w.doors-n.doors),Math.abs(w.fov-n.fov),Math.abs(w.near-n.near),Math.abs(w.fog-n.fog))}
  })
  const ssim=rows.map(r=>r.ssim),usual=low(ssim,.5)
  // A picture stands out if it is bad, much worse than its neighbours, or
  // if an error appears in or leaves a 16 px block.
  const odd=rows.filter((r,i)=>r.ssim<.98||r.ssim<usual-.01||r.jump&&Math.abs(r.jump[0])>24&&r.jumped>3||!r.same||r.apart>1e-3||r.state>1e-6)
  return {id:drive.id,note:drive.note,exact:drive.exact,frames:rows.length,ssim:{mean:mean(ssim),p5:low(ssim,.05),min:Math.min(...ssim)},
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
      return `<figure><img loading="lazy" src="${r.id}/web/${r.exact?n.replace('jpg','png'):n}"> <img loading="lazy" src="${r.id}/${name}/${n}"><figcaption>${p.t.toFixed(2)}초 SSIM ${f(p.ssim)} ΔE ${f(p.deltaE,2)} 블록 변화 ${p.jump?.join(', ')??''}</figcaption></figure>`
    }).join('')).join(''))
  console.log(table)
}

const results=[];let failed=0,browser
try{
  for(const drive of list){
    const dir=join(out,drive.id),pictures=join(dir,'web')
    try{
      const page=await fetch(base+'/').then(r=>r.text())
      const key=createHash('sha256').update(JSON.stringify(drive)).update(page).update(drive.app?clockwork.toString()+film+(drive.insets?hand.toString()+quickly:''):steps.toString()).digest('hex')
      const known=await readFile(join(dir,'web.key'),'utf8').catch(()=>'')
      await hold()
      let started=Date.now()
      if(o.fresh||known!==key){
        await rm(dir,{recursive:true,force:true})
        await web(browser??=await openBrowser(),drive,pictures+'.part')
        await rename(pictures+'.part',pictures);await writeFile(join(dir,'web.key'),key)
        console.error(drive.id,'웹',((Date.now()-started)/1000).toFixed(0)+'초')
      }
      if(o['web-only']||o.paced&&drive.app)continue
      await hold()
      started=Date.now()
      const input=join(dir,'drive.json'),native=join(dir,o.paced?'paced':'native')
      await rm(native,{recursive:true,force:true})
      await writeFile(input,JSON.stringify(drive))
      let said
      if(drive.app){
        said=await play(drive,native)
        await run(binary,['--pictures',pictures,native])
        for(const f of await readdir(native))if(f.endsWith('.png'))await rm(join(native,f))
      }else await run(binary,[input,pictures,native,...(o.paced?['--paced']:[])])
      console.error(drive.id,'네이티브',((Date.now()-started)/1000).toFixed(0)+'초')
      const own=await lines(join(native,'native.jsonl'))
      const r=judge(drive,await lines(join(pictures,'web.jsonl')),said?own.map((p,i)=>({...said[i],...p})):own)
      await writeFile(join(dir,(o.paced?'paced':'native')+'.json'),JSON.stringify(r))
      results.push(r)
      for(const p of r.rows.filter(p=>!p.same||p.state>1e-6).slice(0,3))console.error(drive.id,p.t.toFixed(2)+'초 상태가 다름',p.state,p.phase,p.web.phase)
      if(o.video)await run('ffmpeg',['-y','-loglevel','error',...['web',o.paced?'paced':'native'].flatMap(n=>['-framerate',String(drive.fps/drive.every),'-pattern_type','glob','-i',join(dir,n,drive.exact&&n==='web'?'0*.png':'0*.jpg')]),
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
