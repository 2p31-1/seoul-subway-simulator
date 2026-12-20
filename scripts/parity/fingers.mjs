// Move the same fingers over the web page of a phone in Chrome and over a
// replay of the native game, and compare the trip, the camera and the touch
// controls after every step.
//   node scripts/parity/fingers.mjs <folder> [--device phone] [--wide] [--steps 300] [--seed 1] [--trip "K3 1 옥수"] [--ride] [--given "tap 200 300,run 5"] [--web-only | --native-only]
// Steps are chosen at random while the page runs: "tap x y", "down id x y",
// "move id x y", "up id", "run seconds" and "derail". The clock of the trip and
// of the controls, which fade and close by themselves, moves in "run" only, by
// 64 frames in a second. --native-only repeats what --web-only left there.
import {execFile} from 'node:child_process'
import {mkdir,readFile,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {parseArgs,promisify} from 'node:util'
import {binary} from './metal.mjs'
import {openBrowser} from './web.mjs'

const {values:o,positionals:[folder]}=parseArgs({allowPositionals:true,options:{
  device:{type:'string',default:'phone'},wide:{type:'boolean'},steps:{type:'string',default:'300'},seed:{type:'string',default:'1'},trip:{type:'string',default:'K3 1 옥수'},
  ride:{type:'boolean'},given:{type:'string'},all:{type:'boolean'},'web-only':{type:'boolean'},'native-only':{type:'boolean'}}})
if(!folder){console.error('fingers.mjs <결과 폴더> [--device phone|small|tablet] [--wide] [--steps 300] [--seed 1]');process.exit(2)}
const out=resolve(folder)
await mkdir(out,{recursive:true})
// Points, pixels in a point and safe areas (top, right, bottom, left).
const [size,scale,upright,flat]={
  phone:[[402,874],3,[62,0,34,0],[0,62,20,62]],small:[[375,667],2,[0,0,0,0],[0,0,0,0]],
  tablet:[[820,1180],2,[0,0,20,0],[0,0,20,0]],mini:[[744,1133],2,[0,0,20,0],[0,0,20,0]]
}[o.device]
const [width,height]=o.wide?size.toReversed():size,insets=o.wide?flat:upright
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5417').replace(/\/$/,'')
const prefs={muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:false,fps:false,volume:.75,terrain:true,roads:true,cars:true,passengers:true}
const [route,dir,station]=o.trip.split(' '),wall=Date.parse('2026-12-19T12:14:05+09:00'),given=o.given?.split(',')

let seed=Number(o.seed)*7919+1
const random=()=>(seed=seed*16807%2147483647)/2147483647
const pick=list=>list[Math.floor(random()*list.length)]
const quarter=v=>Math.round(v*4)/4
/** Fingers which are down: what they hold, and where they are. */
const held=new Map()
const clip=(v,high)=>quarter(Math.max(1,Math.min(high-1,v)))
function lay(on,x,y){
  const id=[1,2,3].find(i=>!held.has(i))
  held.set(id,{on,x,y})
  return `down ${id} ${x} ${y}`
}
function next(at){
  // Not what leaves the trip or the page, nor what opens a list of the system.
  const away=/운행 종료|나가기|처음부터|다시|노선도로|회차|반대|분기|전체 화면|OpenStreetMap|자료 출처|도쿄|홈 화면/
  const middle=([x,y,w,h])=>[quarter(x+w*(.2+.6*random())),quarter(y+h*(.2+.6*random()))]
  const tap=list=>list.length?'tap '+middle(pick(list).rect).join(' '):undefined
  const free=at.targets.filter(t=>t.free&&t.kind!=='SELECT'&&!away.test(t.name)&&!/time|range/.test(t.kind))
  if(at.riding===false)return tap(at.targets.filter(t=>t.free&&/운행 계속/.test(t.name)))??'run 1'
  if(held.size){
    const [id,f]=pick([...held])
    const r=random()
    if(at.stage!=='on'||at.sheet||r<.2){held.delete(id);return 'up '+id}
    if(r<.4&&f.on==='lever')return 'run '+pick([.0625,.125,.25,.3125,.5,1,2])
    if(r<.47&&f.on==='scene'&&held.size<2)return lay('scene',...at.open[Math.floor(random()*at.open.length)])
    // Buttons do not hear a second finger in the page. They do in the
    // application.
    if(r<.52&&f.on==='lever')return 'tap '+pick(at.open).join(' ')
    const far=()=>(random()<.5?-1:1)*pick([3,6,9,20,33,47,90,150])
    f.x=clip(f.x+far(),width);f.y=clip(f.y+far(),height)
    return `move ${id} ${f.x} ${f.y}`
  }
  const r=random()
  if(at.sheet||at.stage!=='on')return r<.75?tap(free)??'run 1':'run '+pick([.5,2,5])
  if(r<.42&&free.length)return tap(free)
  if(r<.5)return 'tap '+pick(at.open).join(' ')
  if(r<.68&&at.lever)return lay('lever',...middle(pick(at.targets.filter(t=>t.lever)).rect))
  if(r<.76)return lay('scene',...pick(at.open))
  if(r<.762&&at.mode==='drive'&&at.phase!=='derailed')return 'derail'
  return 'run '+pick([.25,.5,1,3,4.5,10,20])
}

const launch='window.__parity=this;this.stage="on";this.hud.update(this.rate);this.host.branch?.(this.sim);return;'
const steps=[],web=[]
if(o['native-only'])for(const [step,at] of JSON.parse(await readFile(join(out,'web.json')))){
  if(web.length)steps.push(step)
  web.push(at)
}
const browser=o['native-only']?undefined:await openBrowser()
if(browser)try{
  const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:scale,isMobile:true,hasTouch:true,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage(),cdp=await context.newCDPSession(page)
  page.setDefaultTimeout(180000)
  await page.route(/\/assets\/game-[^/]*\.js(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:(await response.text()).replace(/(^|[^\w.$])begin\(\)\s*\{/,m=>m+launch)})
  })
  const [top,right,bottom,left]=insets
  await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:{top,right,bottom,left}})
  await page.addInitScript(([prefs,wall])=>{
    Date.now=()=>wall
    localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs));localStorage.setItem('seoul:install-guide:v1','1')
    // The timers of the lever and of what fades or closes run by the clock of
    // the trip.
    const set=window.setTimeout.bind(window),clear=window.clearTimeout.bind(window)
    let now=1e6,serial=1e9,due=[]
    window.setTimeout=(f,ms,...a)=>{
      if(![135,180,300,310,3200,4000,8000,9000].includes(ms))return set(f,ms,...a)
      due.push({id:++serial,at:now+ms,f});return serial
    }
    window.clearTimeout=id=>{if(id>1e9)due=due.filter(t=>t.id!==id);else clear(id)}
    Object.defineProperty(Event.prototype,'timeStamp',{get:()=>now})
    window.__pass=ms=>{
      const end=now+ms
      for(;;){
        due.sort((a,b)=>a.at-b.at||a.id-b.id)
        if(!due.length||due[0].at>end)break
        const t=due.shift();now=t.at;t.f()
      }
      now=end
    }
  },[prefs,wall])
  await page.goto(base+'/?'+new URLSearchParams({route,station,dir}))
  await page.waitForSelector('#drive')
  await page.addStyleTag({content:'#install-help{display:none!important}*{overflow-anchor:none!important}*,:before,:after{transition:none!important;animation:none!important}'})
  await page.evaluate(s=>document.querySelector(s).click(),o.ride?'#ride':'#drive')
  await page.waitForFunction(()=>window.__parity)
  await page.waitForTimeout(500)
  const state=()=>page.evaluate(([width,height])=>{
    const g=window.__parity,s=g.sim,w=g.world,sheet=document.querySelector('#sheet'),root=document.querySelector('#game')
    const kept=JSON.parse(localStorage.getItem('ts:prefs:v1')),riding=document.querySelector('#seoul').hidden
    const box=e=>{const r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height]}
    const name=e=>(e.getAttribute('aria-label')??'')+' '+e.textContent.trim()
    const seen=sheet.open?sheet:riding?root:document.querySelector('#seoul')
    const targets=[...seen.querySelectorAll('button,input,select,a')].flatMap(t=>{
      const r=t.getBoundingClientRect(),hit=r.width&&document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)
      return r.width?[{free:!!hit&&(t===hit||t.contains(hit))&&!t.disabled,lever:!!t.closest('#driver'),rect:box(t),kind:t.tagName+':'+(t.type??''),name:name(t)}]:[]
    }).map(t=>t.kind==='SELECT:select-one'?{...t,kind:'SELECT'}:t)
    const shown=riding&&!sheet.open&&g.stage==='on'&&root.classList.contains('touch-cab')&&!s.derailment
    const spots=shown?[...root.querySelectorAll('button')].filter(e=>e.getClientRects().length&&getComputedStyle(e).visibility!=='hidden').map(e=>[name(e),box(e),!e.disabled,
      e.getAttribute('aria-pressed')??e.getAttribute('aria-expanded')]):null
    // Where a finger finds the scene.
    const open=[]
    for(let y=20;y<height;y+=height/23)for(let x=20;x<width;x+=width/11)if(document.elementFromPoint(x,y)?.id==='view')open.push([Math.round(x),Math.round(y)])
    const driver=root.querySelector('#driver'),list=sheet.open?sheet:null
    return {
      sheet:sheet.open?sheet.querySelector('h2').textContent.split(' · ')[0]:'',riding,muted:kept.muted,volume:kept.volume,weather:kept.weather,quality:kept.quality,
      layers:['terrain','roads','cars','passengers'].map(k=>kept[k]),targets,open,lever:shown&&driver?.getClientRects().length?box(driver):null,
      scrolled:list?[list,...list.querySelectorAll('*')].filter(t=>t.clientHeight&&t.scrollHeight>t.clientHeight+1&&/auto|scroll/.test(getComputedStyle(t).overflowY)).map(t=>t.scrollTop):null,
      stage:g.stage,rate:g.rate,hidden:g.hud.hidden,view:w.mode,car:w.car,sitting:w.sitting,phase:s.phase,mode:s.mode,notch:s.notch,reverser:s.reverser,
      ato:s.ato,autoDoors:s.autoDoors,headlight:s.headlight,foglight:s.foglight,cutOut:s.brakes.cutOut,position:s.position,elapsed:s.elapsed,distance:s.distanceTravelled,
      mouseLook:kept.mouseLook,fps:kept.fps,assist:kept.assist,turn:[w.rot.x,w.rot.y],fov:w.fov,offset:w.offset,
      fingers:shown?{panel:[...root.querySelectorAll('.sheet')].find(e=>!e.hidden)?.id.slice(6)??'',awake:root.classList.contains('awake'),
        grip:['gripped','arming'].map(c=>driver.classList.contains(c)),spots}:null
    }
  },[width,height])
  web.push(await state())
  // Each event tells only of the finger which has changed.
  const points=new Map()
  const send=(type,id)=>{const [x,y]=points.get(id);return cdp.send('Input.dispatchTouchEvent',{type,touchPoints:[{id,x,y}]})}
  for(let i=0;i<(given?.length??Number(o.steps));i++){
    const step=given?given[i]:i?next(web.at(-1)):`tap ${Math.round(width*.5)} ${Math.round(height*.4)}`
    const [word,...rest]=step.split(' '),[a,b,c]=rest.map(Number)
    if(word==='run')await page.evaluate(seconds=>{
      const g=window.__parity,world=document.querySelector('#seoul')
      for(let i=0;i<Math.round(64*seconds);i++){
        window.__pass(15.625)
        if(g.stage!=='on'||!world.hidden)continue
        const phase=g.sim.phase;g.sim.step(g.rate/64)
        if(g.sim.phase!==phase)g.host.branch?.(g.sim)
        if(g.sim.phase==='end')g.pause(true)
        g.hud.touch?.update()
      }
      g.hud.update(g.rate)
    },a)
    else if(word==='derail')await page.evaluate(()=>{
      const g=window.__parity,s=g.sim
      s.ato=false
      if(s.remaining>400)s.position+=300
      s.phase='driving';s.speed=26;s.derail('overspeed',0,1)
      g.hud.update(g.rate)
    })
    else if(word==='tap'){points.set(9,[a,b]);await Promise.all([send('touchStart',9),send('touchEnd',9)])}
    else if(word==='down'){points.set(a,[b,c]);await send('touchStart',a)}
    else if(word==='move'){points.set(a,[b,c]);await send('touchMove',a)}
    else if(word==='up')await send('touchEnd',a)
    await page.waitForTimeout(word==='tap'?60:20)
    await page.evaluate(()=>{
      const g=window.__parity,riding=document.querySelector('#seoul').hidden
      // As much time as the replay takes to show this.
      if(g.stage!=='on'||!riding)window.__pass(15.625)
      if(riding)g.world.render(performance.now())
      if(g.stage==='on')g.hud.update(g.rate)
    })
    steps.push(step);web.push(await state())
    if(!given&&(web.at(-1).phase==='end'||web.at(-1).stage==='off'))break
  }
}finally{await browser.close()}
await writeFile(join(out,'web.json'),JSON.stringify(web.map((at,i)=>[steps[i-1]??'',at]),null,1))
console.log('웹',steps.length,'단계')
if(o['web-only'])process.exit()

const script=['pick '+o.trip,'run .1','push '+(o.ride?'탑승하기':'직접 운전'),'open','hold','state'],where=new Map()
for(const step of steps){
  const [word,a,b,c]=step.split(' ')
  if(word==='tap')script.push(`point down ${a} ${b} 9`,`point up ${a} ${b} 9`)
  else if(word==='run')script.push('go',step,'hold')
  else if(word==='derail')script.push(word)
  else{
    if(word!=='up')where.set(a,`${b} ${c}`)
    script.push(`point ${word} ${where.get(a)} ${a}`)
  }
  script.push('state')
}
const play=join(out,'play.txt')
await writeFile(play,script.join('\n')+'\n')
const {stdout}=await promisify(execFile)(binary,['--native','--mute','--hz','64','--wall',String(wall),'--size',width+'x'+height,'--scale',String(scale),'--insets',insets.join(),'--prefs',JSON.stringify(prefs),'--play',play],{maxBuffer:1<<28})
const native=stdout.split('\n').filter(l=>l.startsWith('state ')).map(l=>JSON.parse(l.slice(6)))
await writeFile(join(out,'native.json'),JSON.stringify(native.map((at,i)=>[steps[i-1]??'',at]),null,1))

/** What differs between the buttons, as text. Both places may be off by the
 * rounding of one point. Low buttons reach four points further up and down in
 * the application. */
function buttons(a,b){
  const left=b.filter(s=>s[0]&&s[0]!=='주간제어기'),list=[]
  for(const [name,rect,on,pressed] of a){
    const [x,y,w,h]=rect,off=(s,r)=>Math.max(...s[1].map((v,i)=>Math.abs(v-r[i])))
    const far=s=>Math.min(off(s,rect),off(s,[x,y-4,w,h+8]))
    left.sort((p,q)=>far(p)-far(q))
    if(!left.length||far(left[0])>1.01){list.push(`${name.replace(/\s+/g,' ')} 앱에 없음 [${rect.map(Math.round)}]${left.length?` (가장 가까운 것 ${left[0][0]} [${left[0][1].map(Math.round)}])`:''}`);continue}
    const s=left.shift()
    if(s[2]!==on)list.push(`${name} 쓸 수 있음 웹 ${on} 앱 ${s[2]}`)
    if(pressed!=null&&s[3]!=null&&String(s[3])!==pressed)list.push(`${name} 눌림 웹 ${pressed} 앱 ${s[3]}`)
  }
  return [...list,...left.map(s=>`${s[0]} 웹에 없음 [${s[1].map(Math.round)}]`)]
}
// The application measures how far two fingers are apart in single precision.
const same=(a,b,tolerance=1e-9)=>a==null||b==null?a==b:Array.isArray(a)?a.length===b.length&&a.every((v,i)=>same(v,b[i],tolerance)):typeof a==='number'?Math.abs(a-b)<=tolerance:typeof a==='string'?a.toLowerCase()===b.toLowerCase():a===b
let wrong=0,shown=0,before=[]
const count={}
web.forEach((w,i)=>{
  const n=native[i],off=[]
  if(!n)off.push(['없음',''])
  else{
    for(const k of Object.keys(w))if(!['targets','open','lever','fingers'].includes(k)&&w[k]!==null&&!same(w[k],n[k],k==='fov'?1e-4:k==='turn'?1e-6:k==='scrolled'?1.5:1e-9))off.push([k,`웹 ${JSON.stringify(w[k])} 앱 ${JSON.stringify(n[k])}`])
    // Menus lie over the controls in the application.
    if(!w.fingers){if(w.stage==='on'&&!w.sheet&&w.riding&&n.fingers&&w.phase!=='derailed')off.push(['조작계','웹 false 앱 true'])}
    else if(!n.fingers)off.push(['조작계','웹 '+!!w.fingers+' 앱 '+!!n.fingers])
    else{
      for(const k of ['panel','awake','grip'])if(!same(w.fingers[k],n.fingers[k]))off.push([k,`웹 ${JSON.stringify(w.fingers[k])} 앱 ${JSON.stringify(n.fingers[k])}`])
      const list=buttons(w.fingers.spots,n.fingers.spots)
      if(list.length)off.push(['단추',list.slice(0,4).join('; ')])
    }
  }
  for(const [k] of off)count[k]=(count[k]??0)+1
  const fresh=off.filter(([k])=>!before.includes(k))
  before=off.map(([k])=>k)
  if(!off.length)return
  wrong++
  if(o.all||fresh.length&&shown++<30)console.log(`${i} ${steps.slice(Math.max(0,i-3),i).join(' → ')}:`,off.slice(0,6).map(([k,v])=>k+' '+v).join(', '))
})
console.log(`${web.length-wrong}/${web.length} 같음`,JSON.stringify(count))
process.exit(wrong?1:0)
