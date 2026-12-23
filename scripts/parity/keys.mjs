// Press the same keys in the web page in Chrome and in a replay of the native
// game, and compare what they change: the trip, the camera, the sheets and
// which control has the keyboard.
//   node scripts/parity/keys.mjs <folder> [--steps 400] [--seed 1] [--size 1440x810] [--scale 1] [--trip "K3 1 옥수"] [--menu [--settings]] [--trips 8] [--ride] [--mouse] [--saved ride.json] [--keys "KeyP,Tab,Enter"] [--web-only | --native-only]
// With --menu they go to the start screen instead of a trip, and with
// --settings mostly to the time in its settings. The keys are
// chosen at random while the page runs, with more weight on those which are in
// use. With --trips they may also leave the trip, take a branch and set out
// again, until that many trips were made. The clock of the trip stands still
// except for the steps which begin with "run". --native-only repeats what
// --web-only left in the folder, with the same options. --keys gives the steps
// instead of chance. --saved begins at the start screen with a trip that was
// cut short, which `seoul-metal --ride` left. With --mouse about half of the steps are clicks on the
// controls and beside them, drags and the wheel: "tap x y", "twice x y",
// "pull x y to-x to-y" and "roll x y points". "late" behind a key lets the letters typed at a select
// begin anew, "text 밤" types a syllable, and the step "derail" causes an
// accident.
import {execFile} from 'node:child_process'
import {copyFile,mkdir,readFile,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {parseArgs,promisify} from 'node:util'
import {binary} from './metal.mjs'
import {openBrowser} from './web.mjs'

const {values:o,positionals:[folder]}=parseArgs({allowPositionals:true,options:{
  steps:{type:'string',default:'400'},seed:{type:'string',default:'1'},size:{type:'string',default:'1440x810'},scale:{type:'string',default:'1'},'web-only':{type:'boolean'},'native-only':{type:'boolean'},all:{type:'boolean'},menu:{type:'boolean'},ride:{type:'boolean'},settings:{type:'boolean'},mouse:{type:'boolean'},trips:{type:'string',default:'0'},keys:{type:'string'},saved:{type:'string'},trip:{type:'string',default:'K3 1 옥수'}}})
if(!folder){console.error('keys.mjs <결과 폴더> [--steps 400] [--seed 1] [--size 1440x810] [--scale 1] [--web-only]');process.exit(2)}
const out=resolve(folder),[width,height]=o.size.split('x').map(Number)
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const prefs={muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:false,fps:false,volume:.75,terrain:true,roads:true,cars:true,passengers:true}
// The scale which the developer tools give a page rounds lines to points and
// halves the wheel, unlike a real screen.
const scaled=Number(o.scale)!==1
const trips=Number(o.trips),given=o.keys?.split(',')
const [route,dir,station]=o.trip.split(' ')
const wall=Date.parse('2026-12-19T12:14:05+09:00')
await mkdir(out,{recursive:true})
if(o.saved)o.menu=true
const stored=o.saved&&await readFile(o.saved,'utf8')

let seed=Number(o.seed)*7919+1
const random=()=>(seed=seed*16807%2147483647)/2147483647
const pick=list=>list[Math.floor(random()*list.length)]
const letters=[...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map(c=>'Key'+c),digits=[...'0123456789'].flatMap(c=>['Digit'+c,'Numpad'+c])
const others=['ArrowUp','ArrowDown','ArrowLeft','ArrowRight','PageUp','PageDown','Minus','Equal','Comma','Period','Slash','BracketLeft','BracketRight','Backslash','F3']
// Whether a key was left down.
let down=false
// What --trips is looking for with the tab key, and for how long.
let goal
/** A step to another trip, or nothing for a key by chance. */
function toward(at){
  if(goal?.sheet!==at.sheet||goal?.stage!==at.stage||goal.left--<0)goal=undefined
  // Return opens the list of a select, which belongs to the system.
  const here=goal&&at.focus&&at.element.startsWith('BUTTON')&&goal.name.test(at.label)
  if(here&&goal.skip<=0){goal=undefined;return 'Enter'}
  if(goal){
    if(here)goal.skip--
    return random()<.06?undefined:goal.back?'Tab shift':'Tab'
  }
  const seek=(name,skip=0,back=false)=>{goal={name,skip,back,left:80,sheet:at.sheet,stage:at.stage};return back?'Tab shift':'Tab'}
  const r=random()
  if(r<.2)return
  if(/시간표|다이아/.test(at.sheet))return r<.7?seek(/\d\d:\d\d/,Math.floor(random()*12)):undefined
  if(at.sheet)return r<.5?'Escape':undefined
  if(!at.riding&&at.offered&&r<.8)return seek(/^계속하기/)
  if(!at.riding)return at.stage==='chart'&&!/^SELECT|^INPUT/.test(at.element)&&r<.5?'KeyG':r<.5?seek(/직접 운전/):r<.6?seek(/탑승하기/):r<.8?seek(/시간표/):seek(/방면|호선/,Math.floor(random()*9))
  if(at.branches?.length&&r<.35)return seek(/분기/,Math.floor(random()*at.branches.length),true)
  if(at.stage==='pause'||at.stage==='finish')return r<.8?seek(/처음부터|반대|회차|돌아가기|운행 종료/,Math.floor(random()*2)):undefined
  if(at.stage==='on'){
    if(r<.04&&at.mode==='drive'&&at.phase!=='derailed')return 'derail'
    if(r<.5)return down?'blur':at.mode==='ride'||at.ato?pick(['run 20','run 60']):'run 20'
    if(r<.62)return pick(['KeyF','KeyT','KeyC','Space'])
    if(r<.68)return 'KeyP'
  }
}
/** Something to do with the mouse. `at.targets` are the controls which the
 * pointer can reach. */
function point(at){
  const r=random(),away=/전체 화면|OpenStreetMap|자료 출처|도쿄|홈 화면/
  const leaves=/탑승하기|직접 운전|운행 종료|나가기|처음부터|다시|회차|반대|분기/
  const within=([x,y,w,h])=>[x+w*(.15+.7*random()),y+h*(.15+.7*random())].map(v=>Math.round(v*4)/4).join(' ')
  // Nor at the edge of a button, which shrinks by 3% while it is pressed and
  // then is not clicked.
  const edge=(x,y)=>at.targets.some(({rect:[l,t,w,h]})=>{const d=Math.min(x-l,y-t,l+w-x,t+h-y);return d>-2&&d<Math.max(w,h)*.03})
  // A round button of a line rises by 2 points under the pointer and leaves it
  // at the lower rim. Whether it is clicked there depends on the time.
  const rim=(x,y)=>at.targets.some(({name,rect:[l,t,w,h]})=>{
    if(!/^\d호선 +\d$/.test(name))return false
    const far=up=>Math.hypot(x-l-w/2,y-t-h/2+up)
    return far(0)<w/2+1&&Math.max(far(0),far(2))>w/2*.97-.5
  })
  // Not on a select or the clock in a field of time, which open a list and a
  // calendar of the system, nor on what leaves the trip or the page.
  const closed=(x,y)=>at.targets.some(({kind,name,rect:[l,t,w,h]})=>y>=t-1&&y<=t+h+1&&((kind==='SELECT'||away.test(name)||!trips&&leaves.test(name))&&x>=l-1&&x<=l+w+1||kind==='INPUT:time'&&x>=l+w-34&&x<=l+w+1))
  const anywhere=()=>{for(;;){const x=Math.min(width-1,Math.round(random()*width)),y=Math.min(height-1,Math.round(random()*height));if(!closed(x,y)&&!edge(x,y)&&!rim(x,y))return x+' '+y}}
  // The wheel and a drag belong to the map, a list or the scene.
  if(r<.12)return `roll ${anywhere()} ${pick([-240,-120,-40,40,120,240])}`
  if(r<.22){
    const on=at.targets.filter(t=>/range/.test(t.kind))
    return `pull ${on.length&&random()<.6?within(pick(on).rect):anywhere()} ${anywhere()}`
  }
  if(r<.25){
    // The first click may close the sheet, and the second one then opens a list
    // of the system.
    const spot=anywhere(),[x,y]=spot.split(' ').map(Number)
    return at.below.some(([l,t,w,h])=>x>=l-1&&x<=l+w+1&&y>=t-1&&y<=t+h+1)?undefined:'twice '+spot
  }
  if(r<.36)return 'tap '+anywhere()
  // A click on a select opens the list of the system.
  const list=at.targets.filter(t=>t.free&&t.kind!=='SELECT'&&!away.test(t.name)&&(trips||!leaves.test(t.name)))
  const spot=list.length&&within(pick(list).rect)
  const free=(x,y)=>!closed(x,y)&&!rim(x,y)
  return spot&&free(...spot.split(' ').map(Number))?'tap '+spot:undefined
}
/** The next key. `at` is what the page shows now. */
function next(at){
  const r=random()
  const text=/^INPUT:(text|time)/.test(at.element),field=text||/^SELECT/.test(at.element)
  // These leave the trip or the page, or open a list of the system.
  const away=/전체 화면|OpenStreetMap|자료 출처|도쿄|홈 화면/.test(at.label)
  const leaves=trips?away:away||/탑승하기|직접 운전|운행 종료|나가기|처음부터|다시|회차|반대|분기/.test(at.label)
  // A letter would choose from the list of a select.
  if(!o.menu&&!at.riding&&!at.sheet&&!field&&r<.3)return 'KeyG'
  if(o.settings&&r<.95){
    if(!at.sheet)return at.focus==='설정'?'Enter':'Tab'
    if(at.sheet!=='환경 설정'||r<.05)return 'Escape'
    if(/^시간대/.test(at.label))return r<.6?'text '+pick(['현','낮','해','밤','직','직'])+(random()<.7?' late':''):r<.85?'Tab':'Tab shift'
    if(/time/.test(at.element))return pick(['Tab','Tab shift','Tab shift','ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Digit1','Digit2','Digit7','Backspace','Backspace','Delete'])
    return r<.5?'Tab shift':'Tab'
  }
  if(o.mouse&&random()<.5){
    const step=point(at)
    if(step)return step
  }
  if(trips){
    const step=toward(at)
    if(step)return step
  }
  if(at.sheet&&r<.15)return 'Escape'
  if(at.stage==='pause'&&r<(trips?.08:.2)||at.stage==='route'&&r<.3)return 'Escape'
  if(r<.45)return pick(['Tab','Tab','Tab','Tab shift'])
  if(r<.6&&!field&&!leaves)return pick(['Enter','Enter','Space'])
  // The names of the times of day begin with syllables.
  if(/^시간대/.test(at.label)&&/^SELECT/.test(at.element)&&random()<.7)return 'text '+pick(['현','낮','해','밤','직','직','직'])+(random()<.2?' late':'')
  // Space and the arrows open the list, which belongs to the system.
  if(/^SELECT/.test(at.element)&&random()<.6)return pick(['Digit1','Digit1','Digit2','Digit3','Digit4',...digits.filter(d=>d[0]==='D'),'KeyB','KeyG shift','Minus'])+(random()<.2?' late':'')
  if(field)return /time/.test(at.element)?pick(['Tab','ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Digit1','Digit2','Backspace','Delete']):'Tab'
  if(at.sheet&&/range/.test(at.element))return pick(['ArrowUp','ArrowDown','ArrowLeft','ArrowRight','PageUp','PageDown','Home','End'])
  // A held key turns the head or the handle while the clock runs, frame by
  // frame.
  if(r<.63&&!o.menu)return down?'blur':'run 1'
  if(r<.66)return 'blur'
  if(at.riding&&r<.72)return (at.held.length||random()<.5?'up ':'down ')+pick(['KeyW','KeyA','KeyS','KeyD','KeyE','KeyQ','ShiftRight','ArrowLeft','ArrowUp shift'])
  let key=pick(random()<.5?letters:random()<.5?digits:others)
  // Space opens the list of a select, and the arrows as well.
  // A key without its number does not scroll, see `go`.
  const how=/^(Page|Arrow)/.test(key)?1:random()
  if(how<.08)key+=' shift'
  else if(how<.11)key+=' alt'
  else if(how<.14)key+=' control'
  else if(how<.2)key+=' repeat'
  return key
}

const launch='window.__parity=this;this.stage="on";this.hud.update(this.rate);this.host.branch?.(this.sim);'+
  // The same as the page does, without its loop of frames.
  'const look=this.host.saved?.look;if(look){this.view(look.view);if(look.view==="passenger"||look.view==="window"){this.world.passengerChoice(look.car,look.sitting);this.hud.view(this.world.mode,this.world.car,this.world.sitting)}this.pause();this.world.render()}else this.keep();return;'
const steps=[],web=[]
let made=0
if(o['native-only'])for(const [step,at] of JSON.parse(await readFile(join(out,'web.json')))){
  if(web.length)steps.push(step)
  web.push(at)
}
const browser=o['native-only']?undefined:await openBrowser(...scaled?['--force-device-scale-factor='+o.scale]:[])
if(browser)try{
  const context=await browser.newContext({...scaled?{viewport:null}:{viewport:{width,height},deviceScaleFactor:1},locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage()
  page.setDefaultTimeout(180000)
  const cdp=await context.newCDPSession(page)
  if(scaled)await cdp.send('Emulation.setDeviceMetricsOverride',{width,height,deviceScaleFactor:0,mobile:false})
  // Links lead outside, also the one which tells of a problem on GitHub.
  await page.context().route(url=>url.protocol==='https:',route=>route.abort())
  await page.route(/\/assets\/game-[^/]*\.js(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:(await response.text()).replace(/(^|[^\w.$])begin\(\)\s*\{/,m=>m+launch)})
  })
  await page.addInitScript(([prefs,wall,stored])=>{
    Date.now=()=>wall
    localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs));localStorage.setItem('seoul:install-guide:v1','1')
    if(stored)localStorage.setItem('ts:ride:v1',stored)
    // The browser itself takes the keyboard behind the last control, which is
    // no other window.
    window.addEventListener('blur',e=>{if(e.isTrusted)e.stopImmediatePropagation()},true)
    // A held control must not repeat by the time the test takes.
    const set=window.setTimeout.bind(window)
    // Where the map is drawn.
    const shift=CanvasRenderingContext2D.prototype.translate,scale=CanvasRenderingContext2D.prototype.scale
    let moved
    CanvasRenderingContext2D.prototype.translate=function(x,y){if(this.canvas.id==='s-map')moved=[x,y];return shift.call(this,x,y)}
    CanvasRenderingContext2D.prototype.scale=function(x,y){if(this.canvas.id==='s-map')window.__map=[(this.canvas.clientWidth/2-moved[0])/x,(this.canvas.clientHeight/2-moved[1])/x,x];return scale.call(this,x,y)}
    // The time at the left edge of the diagram, from the first time written.
    const write=CanvasRenderingContext2D.prototype.fillText
    CanvasRenderingContext2D.prototype.fillText=function(text,x,...a){
      if(this.canvas.id==='diagram'&&/^\d\d:\d\d$/.test(text)&&x<=86+(this.canvas.clientWidth-101)/6)window.__edge=text.slice(0,2)*3600+text.slice(3)*60-Math.round((x-72)*3600/(this.canvas.clientWidth-101))
      return write.call(this,text,x,...a)
    }
    // How long ago the last letter was typed at the same control.
    const typed=new WeakMap()
    window.addEventListener('keypress',e=>{if(!e.target.matches?.('select'))return;window.__gap=e.timeStamp-(typed.get(e.target)??-1e9);typed.set(e.target,e.timeStamp)},true)
    window.setTimeout=(f,ms,...a)=>ms===310||ms===135?0:set(f,ms,...a)
  },[prefs,wall,stored])
  await page.goto(base+'/?'+new URLSearchParams({route,station,dir}))
  await page.waitForSelector('#drive')
  // The application has no button to install the page. Nor has it what
  // belongs to the browser itself: marking any text by a drag, and to hold
  // what is seen in its place when something appears above it.
  await page.addStyleTag({content:'#install-help{display:none!important}*{overflow-anchor:none!important}:not(input){user-select:none!important}'})
  if(!o.menu){
    // No further than needed, as the application does it.
    await page.evaluate(()=>{
      const e=document.querySelector('#drive'),r=e.getBoundingClientRect(),hit=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)
      if(!e.contains(hit))e.scrollIntoView({block:'nearest'})
    })
    const at=await page.evaluate(s=>{const r=document.querySelector(s).getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]},o.ride?'#ride':'#drive')
    await page.mouse.click(...at)
    await page.waitForFunction(()=>window.__parity)
  }
  await page.waitForTimeout(500)
  const state=()=>page.evaluate(()=>{
    const last=window.__parity,g=last?.stage==='off'?undefined:last,s=g?.sim,w=g?.world,e=document.activeElement,sheet=document.querySelector('#sheet')
    const code=k=>k.startsWith('Key')?`Letter(${k.charCodeAt(3)})`:k.replace('Arrow','')
    const kept=JSON.parse(localStorage.getItem('ts:prefs:v1'))
    const name=e.type==='range'?'음량':e.getAttribute('aria-label')||e.labels?.[0]?.firstChild?.textContent.trim()||e.labels?.[0]?.textContent.trim()||e.closest('#game')&&e.title||e.textContent.trim()||e.title||(e.placeholder?'역 이름 · 역번호':'')
    const top=e.closest('#sheet')||!sheet.open
    const seen=sheet.open?sheet:document.querySelector(document.querySelector('#seoul').hidden?'#game':'#seoul')
    const targets=[...seen.querySelectorAll('button,input,select,a')].flatMap(t=>{
      const r=t.getBoundingClientRect(),hit=r.width&&document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)
      const free=hit&&(t===hit||t.contains(hit))
      return free||r.width&&(t.matches('select')||t.type==='time')?[{free,rect:[r.x,r.y,r.width,r.height],kind:t.tagName+(/range|time/.test(t.type)?':'+t.type:''),name:(t.getAttribute('aria-label')??'')+' '+t.title+' '+t.textContent}]:[]
    })
    const scrolled=[seen,...seen.querySelectorAll('*')].filter(t=>t.clientHeight&&t.scrollHeight>t.clientHeight+1&&/auto|scroll/.test(getComputedStyle(t).overflowY)).map(t=>t.scrollTop)
    return {
      sheet:sheet.open?sheet.querySelector('h2').textContent.split(' · ')[0]:'',riding:document.querySelector('#seoul').hidden,muted:kept.muted,volume:kept.volume,
      row:e.matches('.s-results button,.d-list button')?[...e.parentNode.querySelectorAll('button')].indexOf(e):null,
      focus:e===document.body||e===sheet||!top?null:name+(e.matches(':focus-visible')?'':' (숨음)'),
      element:e.tagName+':'+(e.type??''),label:name+' '+e.textContent,route:document.querySelector('#route').value,station:Number(document.querySelector('#station').value),time:kept.time,light:kept.light,weather:kept.weather,quality:kept.quality,
      captions:kept.captions??null,offered:document.querySelector('#seoul').hidden||document.querySelector('#saved').hidden?null:document.querySelector('#saved small').textContent,
      layers:['terrain','roads','cars','passengers'].map(k=>kept[k]),stage:null,booked:document.querySelector('#schedule').classList.contains('booked'),
      below:sheet.open?[...document.querySelectorAll('#seoul select,#seoul input[type=time]')].map(t=>{const r=t.getBoundingClientRect();return [r.x,r.y,r.width,r.height]}):[],
      targets,scrolled,map:document.querySelector('#seoul').hidden?null:window.__map,
      scenery:sheet.open&&sheet.querySelector('#light')?[sheet.querySelector('#light').selectedIndex,sheet.querySelector('#scene-time').value]:null,
      vehicle:document.querySelector('#car-choice').selectedIndex,trains:sheet.open&&sheet.querySelector('#service-kind')?[...sheet.querySelectorAll('select')].map(s=>s.selectedIndex):null,
      marked:sheet.open&&sheet.querySelector('.d-list [aria-current]')?[[...sheet.querySelectorAll('.d-list button')].findIndex(b=>b.ariaCurrent),window.__edge]:null,...(g?{
      stage:g.stage,rate:g.rate,hidden:g.hud.hidden,view:w.mode,car:w.car,sitting:w.sitting,phase:s.phase,mode:s.mode,notch:s.notch,reverser:s.reverser,
      ato:s.ato,autoDoors:s.autoDoors,headlight:s.headlight,foglight:s.foglight,cutOut:s.brakes.cutOut,position:s.position,
      trip:[s.course.line.code,s.course.dir,s.plan.start,s.calls.length,s.plan.service?.start??0,s.results.length],from:s.calls[0].stop.name,
      elapsed:s.elapsed,distance:s.distanceTravelled,began:s.environmentStart,
      branches:[...document.querySelectorAll('#branch-choice button')].map(b=>b.textContent),
      mouseLook:kept.mouseLook,fps:kept.fps,assist:kept.assist,held:[...g.keys].map(code),turn:[w.rot.x,w.rot.y],fov:w.fov,offset:w.offset}:{})
    }
  })
  web.push(await state())
  if(!o.menu&&web[0].from!==station)throw Error(`역 없음: ${o.trip} (열린 역 ${web[0].from})`)
  for(let i=0;i<(given?.length??Number(o.steps));i++){
    let step=given?given[i]:next(web.at(-1))
    const [word,...rest]=step.split(' ')
    await page.evaluate(()=>{
      window.__gap=null
      window.__at=[...document.querySelectorAll('*')].filter(t=>t.scrollTop||t.scrollHeight>t.clientHeight+1).map(t=>[t,t.scrollTop])
    })
    if(rest.includes('late'))await page.waitForTimeout(1200)
    if(word==='run')await page.evaluate(seconds=>{
      const g=window.__parity
      if(!g||g.stage==='off')return
      for(let i=0;i<64*seconds&&g.stage==='on';i++){const phase=g.sim.phase;g.remember();g.sim.step(g.rate/64);if(g.world.flying)g.stepFlight(1/64);if(g.sim.phase!==phase)g.host.branch?.(g.sim);if(g.sim.phase==='end')g.pause(true)}
      g.hud.update(g.rate)
    },Number(rest[0]))
    else if(word==='derail')await page.evaluate(()=>{
      const g=window.__parity,s=g?.sim
      if(!s||g.stage==='off')return
      s.ato=false
      if(s.remaining>400)s.position+=300
      s.phase='driving';s.speed=26;s.derail('overspeed',0,1)
      g.hud.update(g.rate)
    })
    else if(word==='text')await cdp.send('Input.dispatchKeyEvent',{type:'char',text:rest[0]})
    else if(word==='tap'||word==='twice'||word==='pull'||word==='roll'){
      const [x,y,a,b]=rest.map(Number)
      await page.mouse.move(x,y)
      if(word==='roll')await page.mouse.wheel(0,a)
      else if(word==='twice')await page.mouse.dblclick(x,y)
      else{
        await page.mouse.down()
        if(word==='pull')await page.mouse.move(a,b)
        await page.mouse.up()
      }
      await page.waitForTimeout(word==='roll'?120:15)
    }
    else if(word==='blur')await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
    else{
      const [key,...how]=word==='down'||word==='up'?rest:[word,...rest]
      const keys=how.filter(h=>h!=='repeat'&&h!=='late').map(h=>({shift:'Shift',alt:'Alt',control:'Control'})[h])
      // The modifier itself is no key of this test. Without a text and a
      // number the key means nothing to the browser, such as a shortcut.
      const go=(type,autoRepeat)=>cdp.send('Input.dispatchKeyEvent',{type:type==='keydown'?'rawKeyDown':'keyUp',code:key,key,autoRepeat,modifiers:['alt','control','','shift'].reduce((all,name,i)=>all|(how.includes(name)?1<<i:0),0)})
      if(word==='down'||word==='up'||how.includes('repeat')||how.includes('alt')||how.includes('control')){
        if(word!=='up')await go('keydown',how.includes('repeat'))
        if(word!=='down')await go('keyup',false)
      }else if(/^Numpad\d/.test(key)&&!keys.length){
        // A digit also without the Num Lock of other keyboards.
        const digit=key.slice(6),about={code:key,key:digit,windowsVirtualKeyCode:96+Number(digit),isKeypad:true}
        await cdp.send('Input.dispatchKeyEvent',{type:'keyDown',text:digit,...about})
        await cdp.send('Input.dispatchKeyEvent',{type:'keyUp',...about})
      }else{
        for(const k of keys)await page.keyboard.down(k)
        await page.keyboard.press(key)
        for(const k of keys)await page.keyboard.up(k)
      }
    }
    if(await page.evaluate(()=>!document.querySelector('#loading').hidden)){
      await page.waitForFunction(()=>document.querySelector('#loading').hidden)
      made++
    }
    await page.waitForFunction(()=>document.querySelector('.d-list')?.textContent!=='열차를 찾고 있습니다.')
    // Behind the last control lies the browser itself, and behind the minutes
    // of a time the button for its calendar. An application has neither, nor
    // the link to the other edition and the help to install the page.
    for(let n=0;n<3&&word==='Tab';n++){
      await page.waitForTimeout(15)
      if(!await page.evaluate(()=>{const e=document.activeElement;return e===document.body||!e.matches('button,input,select,a')||e.href?.endsWith('tokyo.html')||e.id==='install-help'||e.type==='time'&&!e.matches(':focus-visible')}))break
      // Nor does the button of the calendar scroll to itself.
      await page.evaluate(()=>{if(document.activeElement.type==='time')for(const [t,top] of window.__at)t.scrollTop=top})
      if(rest.includes('shift'))await page.keyboard.down('Shift')
      await page.keyboard.press('Tab')
      if(rest.includes('shift'))await page.keyboard.up('Shift')
    }
    // A key which ends the trip shows the report with the next frame.
    await page.evaluate(()=>{const g=window.__parity;if(g?.stage==='on'&&g.sim.phase==='end')g.pause(true)})
    // The limits of a view are applied when it is drawn.
    await page.evaluate(()=>{if(document.querySelector('#seoul').hidden)window.__parity?.world.render(performance.now())})
    await page.waitForTimeout(/^(Arrow|Page|Home|End|Space)/.test(word)&&web.at(-1).scrolled.length?250:15)
    down=word==='down'||down&&word!=='blur'
    // The computer may have been slow as well.
    if(!rest.includes('late')&&await page.evaluate(()=>window.__gap>1000&&window.__gap<1e8))step+=' late'
    steps.push(step);web.push(await state())
    const at=web.at(-1)
    if(given)continue
    if(trips?made>=trips:at.phase==='end'||at.stage==='loading'||at.stage==='off'){
      if(!trips){steps.pop();web.pop()}
      break
    }
  }
}finally{await browser.close()}
await writeFile(join(out,'web.json'),JSON.stringify(web.map((at,i)=>[steps[i-1]??'',at]),null,1))
console.log('웹',steps.length,'단계')
if(o['web-only'])process.exit()

const script=['pick '+o.trip,...(o.menu?[]:['run .1','push '+(o.ride?'탑승하기':'직접 운전'),'open']),'hold','state']
for(const step of steps){
  const [word,x,y,a,b]=step.split(' ')
  if(word==='tap')script.push(`move ${x} ${y}`,'press left','release left')
  else if(word==='twice')script.push(`move ${x} ${y}`,'press left','release left','run .02','press left','release left')
  else if(word==='pull')script.push(`move ${x} ${y}`,'press left',`move ${a} ${b}`,'release left')
  else if(word==='roll')script.push(`move ${x} ${y}`,'wheel '+a)
  else if(word==='run')script.push('go',step,'hold')
  else if(word==='blur'||word==='derail')script.push(word)
  else if(word==='text')script.push(...step.includes(' late')?['run 1.2']:[],step.replace(' late',''))
  else if(step.includes(' late'))script.push('run 1.2','key '+step)
  else script.push(word==='down'||word==='up'?step:'key '+step)
  script.push('open')
  script.push('state')
}
const play=join(out,'play.txt')
await writeFile(play,script.join('\n')+'\n')
// The application writes to its copy.
const ride=join(out,'ride.json')
if(o.saved)await copyFile(o.saved,ride)
const {stdout}=await promisify(execFile)(binary,['--native','--mute',...(o.saved?['--ride',ride]:[]),'--hz','64','--wall',String(wall),'--size',o.size,'--scale',o.scale,'--prefs',JSON.stringify(prefs),'--play',play],{maxBuffer:1<<28})
const native=stdout.split('\n').filter(l=>l.startsWith('state ')).map(l=>JSON.parse(l.slice(6)))
await writeFile(join(out,'native.json'),JSON.stringify(native.map((at,i)=>[steps[i-1]??'',at]),null,1))

// The page describes some buttons by a longer text than the application.
const names=Object.fromEntries(Object.entries({'열차 위치·시각표':'열차 위치','드론 시점':'드론','회생제동 개방':'회생제동','회생제동 복귀':'회생제동','자동문 전환':'자동문','부저가 끝나고 전진·노치 N에서 다음 정차역까지 자동운전':'ATO 출발','자동운전 해제':'ATO 해제','주행으로 돌아가기':'닫기','차량 앉기':'앉기','전진 선택 [':'전진','역전기 중립 선택 \\':'중립','후진 선택 ]':'후진'}).map(e=>e.map(t=>t.replaceAll(' ',''))))
const plain=v=>{
  if(v==null)return null
  const hidden=v.endsWith(' (숨음)'),name=v.replace(/ \(숨음\)$/,'').replace(/ view$/,'').replace(/ \([^)]*\)$/,'').replace(/ · (정차 후.*|Y|F3)$/,'').replace(/[\s\u3000]+/g,'')
  return (names[name]??(/운전전환|원핸들|투핸들/.test(name)?'운전 전환':name))+(hidden?' (숨음)':'')
}
const minutes=t=>t.slice(0,2)*60+Number(t.slice(3))
// The clock of the page stands still, that of the replay runs on.
const later=(a,b,clock)=>a===b||!!a&&!!b&&minutes(b)>=minutes(a)&&minutes(b)-minutes(a)<=Math.floor((wall%60000+clock)/60000)
const same=(key,a,b,clock)=>key==='map'&&a==null||(a==null||b==null?a==b:
  key==='map'?a.every((v,i)=>Math.abs(v-b[i])<1e-4*Math.max(100,Math.abs(v))):key==='scrolled'?a.length===b.length&&a.every((v,i)=>Math.abs(v-b[i])<1.5):
  // The volume has single precision in the application.
  key==='scenery'?a[0]===b[0]&&later(a[1],b[1],clock):key==='time'?later(a,b,clock):
  key==='marked'?a[0]===b[0]&&(a[1]-b[1])%86400===0:key==='began'?b-a>-1e-3&&b-a<=clock:key==='focus'?b===''||b===' (숨음)'||plain(a)===plain(b):key==='volume'?Math.abs(a-b)<1e-6:typeof a==='number'&&key!=='position'?Math.abs(a-b)<1e-9:
  Array.isArray(a)?a.length===b.length&&a.every((v,i)=>same('',v,b[i])):typeof a==='string'&&typeof b==='string'?a.toLowerCase()===b.toLowerCase():a===b)
let wrong=0,shown=0,before=[]
const count={}
web.forEach((w,i)=>{
  const n=native[i],off=n?Object.keys(w).filter(k=>!['element','label','targets','below'].includes(k)&&!same(k,w[k],n[k],n.clock)):['없음']
  for(const k of off)count[k]=(count[k]??0)+1
  // A difference stays until something else is done.
  const fresh=off.filter(k=>!before.includes(k))
  before=off
  if(!off.length)return
  wrong++
  if(o.all||fresh.length&&shown++<30)console.log(`${i} ${steps.slice(Math.max(0,i-3),i).join(' → ')}:`,off.slice(0,6).map(k=>`${k} 웹 ${JSON.stringify(w[k])} 앱 ${JSON.stringify(n?.[k])}`).join(', '))
})
console.log(`${web.length-wrong}/${web.length} 같음`,JSON.stringify(count))
process.exit(wrong?1:0)
