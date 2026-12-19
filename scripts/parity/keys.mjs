// Press the same keys in the web page in Chrome and in a replay of the native
// game, and compare what they change: the trip, the camera, the sheets and
// which control has the keyboard.
//   node scripts/parity/keys.mjs <folder> [--steps 400] [--seed 1] [--size 1440x810] [--trip "K3 1 옥수"] [--menu] [--web-only]
// With --menu they go to the start screen instead of a trip. The keys are chosen at random while the page runs, with more weight on
// those which are in use. The clock of the trip stands still except for the
// steps which begin with "run".
import {execFile} from 'node:child_process'
import {mkdir,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {parseArgs,promisify} from 'node:util'
import {binary} from './metal.mjs'
import {openBrowser} from './web.mjs'

const {values:o,positionals:[folder]}=parseArgs({allowPositionals:true,options:{
  steps:{type:'string',default:'400'},seed:{type:'string',default:'1'},size:{type:'string',default:'1440x810'},'web-only':{type:'boolean'},all:{type:'boolean'},menu:{type:'boolean'},trip:{type:'string',default:'K3 1 옥수'}}})
if(!folder){console.error('keys.mjs <결과 폴더> [--steps 400] [--seed 1] [--size 1440x810] [--web-only]');process.exit(2)}
const out=resolve(folder),[width,height]=o.size.split('x').map(Number)
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const prefs={muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:false,fps:false,volume:.75,terrain:true,roads:true,cars:true,passengers:true}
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
/** The next key. `at` is what the page shows now. */
function next(at){
  const r=random()
  const text=/^INPUT:(text|time)/.test(at.element),field=text||/^SELECT/.test(at.element)
  // These leave the trip or the page, or open a list of the system.
  const leaves=/탑승하기|직접 운전|운행 종료|나가기|처음부터|다시|회차|반대|전체 화면|OpenStreetMap|자료 출처|도쿄|홈 화면|분기/.test(at.label)
  if(!o.menu&&!at.riding&&!at.sheet&&r<.3)return 'KeyG'
  if(at.sheet&&r<.15)return 'Escape'
  if(at.stage==='pause'&&r<.2||at.stage==='route'&&r<.3)return 'Escape'
  if(r<.45)return pick(['Tab','Tab','Tab','Tab shift'])
  if(r<.6&&!field&&!leaves)return pick(['Enter','Enter','Space'])
  if(field)return /time/.test(at.element)?pick(['Tab','ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Digit1','Digit2']):'Tab'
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
const browser=await openBrowser()
const steps=[],web=[]
try{
  const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:1,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage()
  page.setDefaultTimeout(180000)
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
    window.setTimeout=(f,ms,...a)=>ms===310||ms===135?0:set(f,ms,...a)
  },[prefs,wall])
  await page.goto(base+'/?'+new URLSearchParams({route,station,dir}))
  await page.waitForSelector('#drive')
  if(!o.menu){
    await page.click('#drive')
    await page.waitForFunction(()=>window.__parity)
  }
  await page.waitForTimeout(500)
  const state=()=>page.evaluate(()=>{
    const g=window.__parity,s=g?.sim,w=g?.world,e=document.activeElement,sheet=document.querySelector('#sheet')
    const code=k=>k.startsWith('Key')?`Letter(${k.charCodeAt(3)})`:k.replace('Arrow','')
    const kept=JSON.parse(localStorage.getItem('ts:prefs:v1'))
    const name=e.getAttribute('aria-label')||e.labels?.[0]?.firstChild?.textContent.trim()||e.labels?.[0]?.textContent.trim()||e.closest('#game')&&e.title||e.textContent.trim()||e.title||(e.placeholder?'역 이름 · 역번호':'')
    const top=e.closest('#sheet')||!sheet.open
    return {
      sheet:sheet.open?sheet.querySelector('h2').textContent.split(' · ')[0]:'',riding:document.querySelector('#seoul').hidden,muted:kept.muted,volume:kept.volume,
      focus:e===document.body||!top?null:name+(e.matches(':focus-visible')?'':' (숨음)'),
      element:e.tagName+':'+(e.type??''),label:name+' '+e.textContent,route:document.querySelector('#route').value,station:Number(document.querySelector('#station').value),time:kept.time,light:kept.light,weather:kept.weather,quality:kept.quality,
      layers:['terrain','roads','cars','passengers'].map(k=>kept[k]),booked:document.querySelector('#schedule').classList.contains('booked'),...(g?{
      stage:g.stage,rate:g.rate,hidden:g.hud.hidden,view:w.mode,car:w.car,sitting:w.sitting,phase:s.phase,mode:s.mode,notch:s.notch,reverser:s.reverser,
      ato:s.ato,autoDoors:s.autoDoors,headlight:s.headlight,foglight:s.foglight,cutOut:s.brakes.cutOut,position:s.position,
      mouseLook:kept.mouseLook,fps:kept.fps,assist:kept.assist,held:[...g.keys].map(code),turn:[w.rot.x,w.rot.y],fov:w.fov,offset:w.offset}:{})
    }
  })
  web.push(await state())
  for(let i=0;i<Number(o.steps);i++){
    const step=next(web.at(-1)),[word,...rest]=step.split(' ')
    if(word==='run')await page.evaluate(()=>{
      const g=window.__parity
      for(let i=0;i<64&&g.stage==='on';i++){const phase=g.sim.phase;g.sim.step(g.rate/64);if(g.sim.phase!==phase)g.host.branch?.(g.sim)}
      g.hud.update(g.rate)
    })
    else if(word==='blur')await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
    else{
      const [key,...how]=word==='down'||word==='up'?rest:[word,...rest]
      const keys=how.filter(h=>h!=='repeat').map(h=>({shift:'Shift',alt:'Alt',control:'Control'})[h])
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
    // Behind the last control lies the browser itself, and behind the minutes
    // of a time the button for its calendar. An application has neither, nor
    // the link to the other edition.
    for(let n=0;n<3&&word==='Tab';n++){
      await page.waitForTimeout(15)
      if(!await page.evaluate(()=>{const e=document.activeElement;return e===document.body||!e.matches('button,input,select,a')||e.href?.endsWith('tokyo.html')||e.type==='time'&&!e.matches(':focus-visible')}))break
      if(rest.length)await page.keyboard.down('Shift')
      await page.keyboard.press('Tab')
      if(rest.length)await page.keyboard.up('Shift')
    }
    // The limits of a view are applied when it is drawn.
    await page.evaluate(()=>{if(document.querySelector('#seoul').hidden)window.__parity?.world.render(performance.now())})
    await page.waitForTimeout(15)
    down=word==='down'||down&&word!=='blur'
    steps.push(step);web.push(await state())
    const at=web.at(-1)
    if(at.phase==='end'||at.stage==='loading'||at.stage==='off'){steps.pop();web.pop();break}
  }
}finally{await browser.close()}
await writeFile(join(out,'web.json'),JSON.stringify(steps.map((s,i)=>[s,web[i+1]]),null,1))
console.log('웹',steps.length,'단계')
if(o['web-only'])process.exit()

const script=[(o.menu?'pick '+o.trip:`depart ${o.trip} drive`),'hold','state']
for(const step of steps){
  const [word]=step.split(' ')
  if(word==='run')script.push('go','run 1','hold')
  else if(word==='blur')script.push('blur')
  else script.push(word==='down'||word==='up'?step:'key '+step)
  script.push('state')
}
const play=join(out,'play.txt')
await writeFile(play,script.join('\n')+'\n')
const {stdout}=await promisify(execFile)(binary,['--native','--mute','--hz','64','--wall',String(wall),'--size',o.size,'--prefs',JSON.stringify(prefs),'--play',play],{maxBuffer:1<<28})
const native=stdout.split('\n').filter(l=>l.startsWith('state ')).map(l=>JSON.parse(l.slice(6)))
await writeFile(join(out,'native.json'),JSON.stringify(steps.map((s,i)=>[s,native[i+1]]),null,1))

// The page describes some buttons by a longer text than the application.
const names=Object.fromEntries(Object.entries({'열차 위치·시각표':'열차 위치','드론 시점':'드론','자유 시점':'자유','비행 모드':'비행','회생제동 개방':'회생제동','회생제동 복귀':'회생제동','자동문 전환':'자동문','주행으로 돌아가기':'닫기','차량 앉기':'앉기','전진 선택 [':'전진','역전기 중립 선택 \\':'중립','후진 선택 ]':'후진'}).map(e=>e.map(t=>t.replaceAll(' ',''))))
const plain=v=>{
  if(v==null)return null
  const hidden=v.endsWith(' (숨음)'),name=v.replace(/ \(숨음\)$/,'').replace(/ view$/,'').replace(/ \([^)]*\)$/,'').replace(/ · 정차 후.*/,'').replace(/[\s\u3000]+/g,'')
  return (names[name]??(/운전전환|원핸들|투핸들/.test(name)?'운전 전환':name))+(hidden?' (숨음)':'')
}
const same=(key,a,b)=>a==null||b==null?a==b:key==='focus'?plain(a)===plain(b):typeof a==='number'&&key!=='position'?Math.abs(a-b)<1e-9:
  Array.isArray(a)?a.length===b.length&&a.every((v,i)=>same('',v,b[i])):typeof a==='string'&&typeof b==='string'?a.toLowerCase()===b.toLowerCase():a===b
let wrong=0
const count={}
web.forEach((w,i)=>{
  const n=native[i],off=n?Object.keys(w).filter(k=>k!=='element'&&k!=='label'&&!same(k,w[k],n[k])):['없음']
  for(const k of off)count[k]=(count[k]??0)+1
  if(!off.length)return
  if(wrong++<(o.all?1e9:12))console.log(`${i} ${steps.slice(Math.max(0,i-3),i).join(' → ')}:`,off.slice(0,6).map(k=>`${k} 웹 ${JSON.stringify(w[k])} 앱 ${JSON.stringify(n?.[k])}`).join(', '))
})
console.log(`${web.length-wrong}/${web.length} 같음`,JSON.stringify(count))
process.exit(wrong?1:0)
