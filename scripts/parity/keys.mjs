// Press the same keys in the web page in Chrome and in a replay of the native
// game, and compare what they change: the trip, the camera, the sheets and
// which control has the keyboard.
//   node scripts/parity/keys.mjs <folder> [--steps 400] [--seed 1] [--size 1440x810] [--trip "K3 1 옥수"] [--menu [--settings]] [--trips 8] [--ride] [--keys "KeyP,Tab,Enter"] [--web-only | --native-only]
// With --menu they go to the start screen instead of a trip, and with
// --settings mostly to the time in its settings. The keys are
// chosen at random while the page runs, with more weight on those which are in
// use. With --trips they may also leave the trip, take a branch and set out
// again, until that many trips were made. The clock of the trip stands still
// except for the steps which begin with "run". --native-only repeats what
// --web-only left in the folder, with the same options. --keys gives the steps
// instead of chance. "late" behind a key lets the letters typed at a select
// begin anew, "text 밤" types a syllable, and the step "derail" causes an
// accident.
import {execFile} from 'node:child_process'
import {mkdir,readFile,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {parseArgs,promisify} from 'node:util'
import {binary} from './metal.mjs'
import {openBrowser} from './web.mjs'

const {values:o,positionals:[folder]}=parseArgs({allowPositionals:true,options:{
  steps:{type:'string',default:'400'},seed:{type:'string',default:'1'},size:{type:'string',default:'1440x810'},'web-only':{type:'boolean'},'native-only':{type:'boolean'},all:{type:'boolean'},menu:{type:'boolean'},ride:{type:'boolean'},settings:{type:'boolean'},trips:{type:'string',default:'0'},keys:{type:'string'},trip:{type:'string',default:'K3 1 옥수'}}})
if(!folder){console.error('keys.mjs <결과 폴더> [--steps 400] [--seed 1] [--size 1440x810] [--web-only]');process.exit(2)}
const out=resolve(folder),[width,height]=o.size.split('x').map(Number)
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const prefs={muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:false,fps:false,volume:.75,terrain:true,roads:true,cars:true,passengers:true}
const trips=Number(o.trips),given=o.keys?.split(',')
const [route,dir,station]=o.trip.split(' ')
const wall=Date.parse('2026-12-19T12:14:05+09:00')
await mkdir(out,{recursive:true})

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
  const how=random()
  if(how<.08)key+=' shift'
  else if(how<.11)key+=' alt'
  else if(how<.14)key+=' control'
  else if(how<.2)key+=' repeat'
  return key
}

const launch='window.__parity=this;this.stage="on";this.hud.update(this.rate);this.host.branch?.(this.sim);return;'
const steps=[],web=[]
let made=0
if(o['native-only'])for(const [step,at] of JSON.parse(await readFile(join(out,'web.json')))){
  if(web.length)steps.push(step)
  web.push(at)
}
const browser=o['native-only']?undefined:await openBrowser()
if(browser)try{
  const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:1,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage()
  page.setDefaultTimeout(180000)
  const cdp=await context.newCDPSession(page)
  await page.route(/\/assets\/game-[^/]*\.js(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:(await response.text()).replace(/(^|[^\w.$])begin\(\)\s*\{/,m=>m+launch)})
  })
  await page.addInitScript(([prefs,wall])=>{
    Date.now=()=>wall
    localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs));localStorage.setItem('seoul:install-guide:v1','1')
    // The browser itself takes the keyboard behind the last control, which is
    // no other window.
    window.addEventListener('blur',e=>{if(e.isTrusted)e.stopImmediatePropagation()},true)
    // A held control must not repeat by the time the test takes.
    const set=window.setTimeout.bind(window)
    // How long ago the last letter was typed at the same control.
    const typed=new WeakMap()
    window.addEventListener('keypress',e=>{if(!e.target.matches?.('select'))return;window.__gap=e.timeStamp-(typed.get(e.target)??-1e9);typed.set(e.target,e.timeStamp)},true)
    window.setTimeout=(f,ms,...a)=>ms===310||ms===135?0:set(f,ms,...a)
  },[prefs,wall])
  await page.goto(base+'/?'+new URLSearchParams({route,station,dir}))
  await page.waitForSelector('#drive')
  if(!o.menu){
    await page.click(o.ride?'#ride':'#drive')
    await page.waitForFunction(()=>window.__parity)
  }
  await page.waitForTimeout(500)
  const state=()=>page.evaluate(()=>{
    const last=window.__parity,g=last?.stage==='off'?undefined:last,s=g?.sim,w=g?.world,e=document.activeElement,sheet=document.querySelector('#sheet')
    const code=k=>k.startsWith('Key')?`Letter(${k.charCodeAt(3)})`:k.replace('Arrow','')
    const kept=JSON.parse(localStorage.getItem('ts:prefs:v1'))
    const name=e.type==='range'?'음량':e.getAttribute('aria-label')||e.labels?.[0]?.firstChild?.textContent.trim()||e.labels?.[0]?.textContent.trim()||e.closest('#game')&&e.title||e.textContent.trim()||e.title||(e.placeholder?'역 이름 · 역번호':'')
    const top=e.closest('#sheet')||!sheet.open
    return {
      sheet:sheet.open?sheet.querySelector('h2').textContent.split(' · ')[0]:'',riding:document.querySelector('#seoul').hidden,muted:kept.muted,volume:kept.volume,
      focus:e===document.body||!top?null:name+(e.matches(':focus-visible')?'':' (숨음)'),
      element:e.tagName+':'+(e.type??''),label:name+' '+e.textContent,route:document.querySelector('#route').value,station:Number(document.querySelector('#station').value),time:kept.time,light:kept.light,weather:kept.weather,quality:kept.quality,
      layers:['terrain','roads','cars','passengers'].map(k=>kept[k]),stage:null,booked:document.querySelector('#schedule').classList.contains('booked'),
      scenery:sheet.open&&sheet.querySelector('#light')?[sheet.querySelector('#light').selectedIndex,sheet.querySelector('#scene-time').value]:null,
      vehicle:document.querySelector('#car-choice').selectedIndex,trains:sheet.open&&sheet.querySelector('#service-kind')?[...sheet.querySelectorAll('select')].map(s=>s.selectedIndex):null,...(g?{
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
    await page.evaluate(()=>{window.__gap=null})
    if(rest.includes('late'))await page.waitForTimeout(1200)
    if(word==='run')await page.evaluate(seconds=>{
      const g=window.__parity
      if(!g||g.stage==='off')return
      for(let i=0;i<64*seconds&&g.stage==='on';i++){const phase=g.sim.phase;g.sim.step(g.rate/64);if(g.sim.phase!==phase)g.host.branch?.(g.sim);if(g.sim.phase==='end')g.pause(true)}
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
    else if(word==='blur')await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
    else{
      const [key,...how]=word==='down'||word==='up'?rest:[word,...rest]
      const keys=how.filter(h=>h!=='repeat'&&h!=='late').map(h=>({shift:'Shift',alt:'Alt',control:'Control'})[h])
      // The modifier itself is no key of this test.
      const go=(type,repeat)=>page.evaluate(([type,code,how,repeat])=>window.dispatchEvent(new KeyboardEvent(type,{code,key:code,bubbles:true,cancelable:true,repeat,shiftKey:how.includes('shift'),altKey:how.includes('alt'),ctrlKey:how.includes('control')})),[type,key,how,repeat])
      if(word==='down'||word==='up'||how.includes('repeat')||how.includes('alt')||how.includes('control')){
        if(word!=='up')await go('keydown',how.includes('repeat'))
        if(word!=='down')await go('keyup',false)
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
      if(rest.includes('shift'))await page.keyboard.down('Shift')
      await page.keyboard.press('Tab')
      if(rest.includes('shift'))await page.keyboard.up('Shift')
    }
    // The limits of a view are applied when it is drawn.
    await page.evaluate(()=>{if(document.querySelector('#seoul').hidden)window.__parity?.world.render(performance.now())})
    await page.waitForTimeout(15)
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
  const [word]=step.split(' ')
  if(word==='run')script.push('go',step,'hold')
  else if(word==='blur'||word==='derail')script.push(word)
  else if(word==='text')script.push(...step.includes(' late')?['run 1.2']:[],step.replace(' late',''))
  else if(step.includes(' late'))script.push('run 1.2','key '+step)
  else script.push(word==='down'||word==='up'?step:'key '+step)
  script.push('open')
  script.push('state')
}
const play=join(out,'play.txt')
await writeFile(play,script.join('\n')+'\n')
const {stdout}=await promisify(execFile)(binary,['--native','--mute','--hz','64','--wall',String(wall),'--size',o.size,'--prefs',JSON.stringify(prefs),'--play',play],{maxBuffer:1<<28})
const native=stdout.split('\n').filter(l=>l.startsWith('state ')).map(l=>JSON.parse(l.slice(6)))
await writeFile(join(out,'native.json'),JSON.stringify(native.map((at,i)=>[steps[i-1]??'',at]),null,1))

// The page describes some buttons by a longer text than the application.
const names=Object.fromEntries(Object.entries({'열차 위치·시각표':'열차 위치','드론 시점':'드론','자유 시점':'자유','비행 모드':'비행','회생제동 개방':'회생제동','회생제동 복귀':'회생제동','자동문 전환':'자동문','부저가 끝나고 전진·노치 N에서 다음 정차역까지 자동운전':'ATO 출발','주행으로 돌아가기':'닫기','차량 앉기':'앉기','전진 선택 [':'전진','역전기 중립 선택 \\':'중립','후진 선택 ]':'후진'}).map(e=>e.map(t=>t.replaceAll(' ',''))))
const plain=v=>{
  if(v==null)return null
  const hidden=v.endsWith(' (숨음)'),name=v.replace(/ \(숨음\)$/,'').replace(/ view$/,'').replace(/ \([^)]*\)$/,'').replace(/ · (정차 후.*|Y|F3)$/,'').replace(/[\s\u3000]+/g,'')
  return (names[name]??(/운전전환|원핸들|투핸들/.test(name)?'운전 전환':name))+(hidden?' (숨음)':'')
}
const minutes=t=>t.slice(0,2)*60+Number(t.slice(3))
// The clock of the page stands still, that of the replay runs on.
const later=(a,b,clock)=>a===b||!!a&&!!b&&minutes(b)>=minutes(a)&&minutes(b)-minutes(a)<=Math.floor((wall%60000+clock)/60000)
const same=(key,a,b,clock)=>a==null||b==null?a==b:
  // The volume has single precision in the application.
  key==='scenery'?a[0]===b[0]&&later(a[1],b[1],clock):key==='time'?later(a,b,clock):
  key==='began'?b-a>-1e-3&&b-a<=clock:key==='focus'?plain(a)===plain(b):key==='volume'?Math.abs(a-b)<1e-6:typeof a==='number'&&key!=='position'?Math.abs(a-b)<1e-9:
  Array.isArray(a)?a.length===b.length&&a.every((v,i)=>same('',v,b[i])):typeof a==='string'&&typeof b==='string'?a.toLowerCase()===b.toLowerCase():a===b
let wrong=0
const count={}
web.forEach((w,i)=>{
  const n=native[i],off=n?Object.keys(w).filter(k=>k!=='element'&&k!=='label'&&!same(k,w[k],n[k],n.clock)):['없음']
  for(const k of off)count[k]=(count[k]??0)+1
  if(!off.length)return
  if(wrong++<(o.all?1e9:12))console.log(`${i} ${steps.slice(Math.max(0,i-3),i).join(' → ')}:`,off.slice(0,6).map(k=>`${k} 웹 ${JSON.stringify(w[k])} 앱 ${JSON.stringify(n?.[k])}`).join(', '))
})
console.log(`${web.length-wrong}/${web.length} 같음`,JSON.stringify(count))
process.exit(wrong?1:0)
