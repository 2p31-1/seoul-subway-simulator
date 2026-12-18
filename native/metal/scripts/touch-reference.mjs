// Chromium reference for the native touch controls (src/ui/touch): boxes,
// computed styles, transparent pictures and the trip behind each state.
//   node scripts/touch-reference.mjs OUT [state...] [--device NAME,...]
//   node scripts/touch-reference.mjs --gestures FILE
// records what the web controls make of random fingers instead.
// STYLES=1 also writes the computed style of every element.
import {chromium} from 'playwright'
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {bundleUi} from './ui.mjs'

const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,'../../..')
const argv=process.argv.slice(2),gestures=argv[0]==='--gestures'&&argv.splice(0,1).length>0,out=argv.shift()
const at=argv.indexOf('--device'),wanted=at<0?undefined:argv.splice(at,2)[1].split(',')
// Same devices as scripts/seoul/check-immersion.mjs: size and safe areas
// (top, right, bottom, left).
const devices=[
  ['se-p',375,667,[20,0,0,0]],['se-l',667,375,[0,0,0,0]],
  ['15-p',393,852,[59,0,34,0]],['15-l',852,393,[0,59,21,59]],
  ['max-p',430,932,[59,0,34,0]],['max-l',932,430,[0,59,21,59]],
  ['pixel-p',412,915,[40,0,0,0]],['pixel-l',915,412,[0,0,0,40]],
  ['mini-p',744,1133,[24,0,20,0]],['mini-l',1133,744,[24,0,20,0]],
  ['pro-p',1024,1366,[24,0,20,0]],['pro-l',1366,1024,[24,0,20,0]],
  ['320-p',320,568,[0,0,0,0]],['320-l',568,320,[0,0,0,0]],
  ['tab-p',393,659,[0,0,0,0]],['tab-l',734,343,[0,0,0,0]]
].filter(d=>!wanted||wanted.includes(d[0]))

const {code}=await bundleUi()
const types={js:'text/javascript',css:'text/css',html:'text/html',json:'application/json',svg:'image/svg+xml',webp:'image/webp',png:'image/png',woff2:'font/woff2',wasm:'application/wasm'}
const shell=readFileSync(join(root,'index.html'),'utf8')
  .replace('</head>','<link rel="stylesheet" href="/fonts/@fontsource-variable/inter/index.css"><link rel="stylesheet" href="/fonts/@fontsource/barlow-condensed/600.css"></head>')
  .replace(/<script[^]*<\/script>/,`<script src="/states.js"></script><script src="/ui.js"></script>`)

// Base states of js/ui/states.js, or more of the same, with what is done on
// top of each. Variants run in order on one page.
const open=name=>`document.querySelector('[data-sheet=${name}]').click()`
const close=`g.hud.touch.open();g.hud.touch.settle()`
const awake=`g.hud.touch.wake(1e6)`
const variants={
  'hud-stop':{'':'',awake,views:open('views'),cab:close+';'+open('cab'),menu:close+';'+open('menu'),
    lefty:close+`;game.classList.add('lefty')`,'lefty-views':open('views')},
  'hud-run':{'':'',awake,grip:close+`;driver.classList.add('gripped')`,emergency:`driver.classList.remove('gripped');s.setNotch(-9);g.hud.update(1)`},
  'hud-brake':{'':'',awake},
  'hud-drone':{'':'',awake},
  'hud-glide':{'':''},
  'hud-doors':{'':'',awake,cab:close+';'+open('cab')},
  'hud-branch':{'':'',awake},
  'hud-changeover':{'':'',awake,cab:close+';'+open('cab')},
  'hud-passenger':{'':'',awake,seated:close+`;g.hud.view('window',3,true)`},
  'hud-ride':{'':'',awake,cab:close+';'+open('cab')},
  'hud-score':{'':''},
  'hud-risk':{'':'',awake},
  'hud-missed':{'':'',awake},
  'hud-fps':{'':'',awake},
  'hud-hidden':{'':''},
  // Situations of one base state, set by hand.
  'hud-more':{
    long:`s.phase='driving';s.doors=0;s.speed=15;s.position+=300;s.target.stop={...s.target.stop,name:'동대문역사문화공원'};g.hud.update(1)`,
    ato:`s.ato=true;g.hud.update(1)`,'ato-awake':awake,
    ready:close+`;s.ato=false;s.speed=0;s.position=s.current.d;s.phase='closed';g.hud.update(1)`,
    'ready-cab':open('cab'),
    buzzer:close+`;s.buzzer=3.2;g.hud.update(1)`,
    neutral:`s.buzzer=0;s.reverser=0;g.hud.update(1)`,
    back:`s.reverser=-1;s.position+=4;s.speed=1;s.phase='driving';g.hud.update(1)`,
    'back-cab':open('cab')
  },
  'hud-alert':{
    notice:`s.changeover.active={power:'AC'};s.changeover.power='DC';s.changeover.notice='절연구간 예고 · AC 전환';s.changeover.location='남태령~선바위';s.changeover.distance=249.5;g.hud.update(1)`,
    'notice-awake':awake,
    blocked:close+`;s.changeover.tractionBlocked=true;s.changeover.notice='AC 전환 필요';s.changeover.distance=0;g.hud.update(1)`,
    'blocked-cab':open('cab')
  },
  'hud-regen':{
    cab:`s.brakes.regen=.353;s.brakes.air=.004;g.hud.update(1);`+open('cab'),
    cut:`s.brakes.cutOut=true;s.brakes.regen=0;s.autoDoors=s.foglight=true;s.driverAssist=true;g.hud.update(1)`
  }
}
const bases={'hud-more':'hud-doors','hud-alert':'hud-changeover','hud-regen':'hud-brake'}
const browser=await chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--force-color-profile=srgb','--hide-scrollbars','--disable-gpu']})

/** The trip in the form of src/ui/touch/trip.rs. */
function trip(){
  const g=__metalGame,s=g.sim,c=s.course,line=c.line,hud=g.hud
  const service=s.plan.service,by=(o,f)=>Object.fromEntries(Object.entries(o??{}).filter(([,v])=>v!=null).map(([k,v])=>[k,f(v)]))
  hud.guide??=undefined
  const b=s.brakes,ch=s.changeover
  const text=q=>document.querySelector(q)?.textContent??''
  return {
    journey:{
      line:{code:line.code,name:text('.trip-name'),short:text('.trip-title .badge'),color:line.color,cars:line.train.count,
        twin:text('#handle-layout')==='투핸들'},
      stations:c.stations.map(p=>({index:p.index,i:p.i,name:p.stop.name,d:p.d,doorSide:c.doorSide(p)})),
      calls:s.calls.map(p=>p.index),
      service:service?{times:by(service.times,v=>({arrive:v[1]??0,depart:v[2]??0,other:v[4]??null})),passes:by(service.passTimes,v=>v)}:null,
      changeover:!!ch,changes:hud.guide?.profile??[]
    },
    trip:{
      mode:s.mode,phase:s.phase,position:s.position,speed:s.speed,notch:s.notch,reverser:s.reverser,autoDoors:s.autoDoors,buzzer:s.buzzer,
      dwell:s.dwell,headlight:s.headlight,foglight:s.foglight,ato:s.ato,atoAvailable:s.atoAvailable,canDispatch:s.canDispatch,
      tractionReady:s.tractionReady,autoBraking:s.autoBraking,driverAssist:s.driverAssist,overLimit:s.overLimit,atReverseBoundary:s.atReverseBoundary,
      lineSpeed:s.lineSpeed,reference:s.reference,suggested:c.suggested(s.position),derailLimit:s.derailLimit,derailRisk:s.derailRisk,
      brakingDistance:s.brakingDistance,terminal:s.terminalSignal??null,current:s.current.index,target:s.target.index,elapsed:s.elapsed,
      environmentStart:s.environmentStart,clock:hud.clock,serviceTime:s.serviceTime,
      changeover:ch?{power:ch.power,signal:ch.signal,neutral:ch.neutral,tractionBlocked:ch.tractionBlocked,distance:Number.isFinite(ch.distance)?ch.distance:null,
        notice:ch.notice,location:ch.location,canSwitchPower:ch.canSwitchPower,canSwitchSignal:ch.canSwitchSignal}:null,
      brakes:{regen:b.regen,air:b.air,cutOut:b.cutOut},results:s.results.map(r=>({name:r.name,error:r.error,score:r.score}))
    },
    show:{
      view:hud.shown[0],dispatch:document.querySelector('#desk-view')?.getAttribute('aria-pressed')==='true',car:hud.shown[1],seated:hud.shown[2],hidden:hud.hidden,rate:1,muted:true,
      fps:document.querySelector('#fps').hidden?null:text('#fps'),
      score:!document.querySelector('#leg-score').hidden,
      branches:[...document.querySelectorAll('#branch-choice button')].map(b=>b.textContent),
      glide:{speed:g.world.glide.speed,height:g.world.glide.height,boost:g.world.glide.boost,boosting:g.world.glide.boosting},
      sheet:[...document.querySelectorAll('.sheet')].find(e=>!e.hidden)?.id.slice(6)??null,
      awake:game.classList.contains('awake'),lefty:game.classList.contains('lefty'),
      gripped:driver.classList.contains('gripped'),fullscreen:!!document.fullscreenEnabled
    }
  }
}
function styles(){
  const keep=['display','fontSize','fontWeight','lineHeight','letterSpacing','color','backgroundColor','backgroundImage','borderRadius','padding','margin','borderTop','boxShadow','textShadow','filter','opacity','gap','columnGap','rowGap','alignItems','justifyContent','width','height','visibility']
  return [...document.querySelectorAll('#heads-up *')].filter(e=>e.getClientRects().length).map(e=>{
    const c=getComputedStyle(e)
    return {n:e.tagName.toLowerCase()+(e.id?'#'+e.id:'')+(typeof e.className==='string'&&e.className?'.'+e.className.trim().replace(/\s+/g,'.'):'')+(e.dataset?.act?'['+e.dataset.act+']':''),...Object.fromEntries(keep.map(k=>[k,c[k]]))}
  })
}
/** Runs in the page: random sequences with a clock of their own. */
function record(){
  const g=__metalGame,hud=g.hud,root=hud.root,Touch=hud.touch.constructor
  hud.touch.dispose()
  let now=0,timers=[],serial=0,seed=20261219
  const random=n=>{seed=(Math.imul(seed,1103515245)+12345)>>>0;return Math.floor(seed/2**32*n)}
  window.setTimeout=(f,ms)=>{timers.push({at:now+ms,id:++serial,f});return serial}
  window.clearTimeout=id=>{timers=timers.filter(t=>t.id!==id)}
  const runs=[]
  for(let n=0;n<160;n++){
    now=0;timers=[]
    const calls=[]
    const sim={mode:'drive',phase:'closed',speed:0,reverser:1,buzzer:0,ato:false,atoAvailable:false,notch:0,remaining:5000,brakingDistance:0}
    const set=n=>{sim.notch=Math.max(-9,Math.min(5,n));sim.ato=false}
    const step=by=>set((sim.ato?0:sim.notch)+by)
    const host={notch:n=>{calls.push('notch '+n);set(n)},press:a=>{calls.push('press '+a);step(a==='power'?1:-1)},
      step:a=>{calls.push('step '+a);step(a==='power'?1:-1)},release:()=>calls.push('release'),hint:()=>calls.push('hint')}
    for(const e of root.querySelectorAll('.sheet'))e.hidden=true
    for(const e of root.querySelectorAll('[data-sheet]'))e.setAttribute('aria-expanded','false')
    const touch=new Touch(root,sim,host),lever=root.querySelector('#driver')
    lever.setPointerCapture=()=>{}
    touch.update()
    const find={power:'#driver [data-act=power]',neutral:'#driver [data-act=neutral]',brake:'#driver [data-act=brake]',emergency:'#driver [data-act=emergency]',
      views:'[data-sheet=views]',cab:'[data-sheet=cab]',menu:'[data-sheet=menu]',drone:'[data-view=drone]','door-auto':'[data-act=door-auto]',
      sound:'.sound',settings:'[data-act=settings]',scene:'#view'}
    const fire=(type,el,id,y)=>{
      const e=new PointerEvent(type,{bubbles:true,cancelable:true,pointerId:id,clientX:0,clientY:y,button:0})
      Object.defineProperty(e,'timeStamp',{value:now});el.dispatchEvent(e)
    }
    const events=[]
    let grip,y=0,t=0
    const at=on=>root.querySelector(find[on])
    for(let i=0;i<24;i++){
      t+=[7,40,120,310,700,2500,4100,9100][random(i&&grip?6:8)]+random(9)
      const open=[...root.querySelectorAll('.sheet')].find(e=>!e.hidden)
      let e
      const sheetAt=[...timers].filter(v=>v.at<=t).length
      const k=random(10)
      if(grip&&k<7)e={do:'move',id:1,on:grip,dy:y+=random(2)?random(60)-30:random(7)-3}
      else if(grip&&k<9){e={do:random(6)?'up':'lost',id:1,on:grip,dy:y};grip=undefined}
      else if(grip){e=random(2)?{do:'cancel'}:{do:'down',id:2,on:'scene'};if(e.do==='cancel')grip=undefined}
      else if(k<6){grip=['power','neutral','brake','emergency'][random(4)];y=0;e={do:'down',id:1,on:grip}}
      else if(k<9){
        // Only what is still there when the event comes.
        const stays=open&&!timers.some(v=>v.at<=t)
        const list=['views','cab','menu','scene',...stays?{views:['drone'],cab:['door-auto'],menu:['sound','settings']}[open.id.slice(6)]:[]]
        e={do:'tap',id:3,on:list[random(list.length)]}
      }else e={do:'set',set:{phase:['closed','driving','missed','open','stopped'][random(5)],ato:!random(3),atoAvailable:!!random(2),reverser:[1,1,0,-1][random(4)]}}
      e.t=t
      for(;;){
        timers.sort((a,b)=>a.at-b.at||a.id-b.id)
        if(!timers.length||timers[0].at>t)break
        const due=timers.shift();now=due.at;due.f();touch.update()
      }
      now=t
      let el=e.on&&at(e.on)
      // A disabled part of the lever lets the finger through to it.
      if(e.on==='power'&&sim.notch>=0&&(sim.reverser===0||sim.phase==='missed'&&sim.reverser!==-1))el=lever
      if(e.do==='down')fire('pointerdown',el,e.id,0)
      if(e.do==='move')fire('pointermove',el,e.id,e.dy)
      if(e.do==='up')fire('pointerup',el,e.id,e.dy)
      if(e.do==='lost')fire('pointercancel',el,e.id,e.dy)
      if(e.do==='tap'){
        fire('pointerdown',el,e.id,0);fire('pointerup',el,e.id,0)
        el.dispatchEvent(new MouseEvent('click',{bubbles:true,detail:1}))
      }
      if(e.do==='cancel')touch.cancel()
      if(e.do==='set'){
        // The game releases the lever at these events.
        if(e.set.phase!==sim.phase&&['stopped','missed','closed'].includes(e.set.phase))touch.cancel()
        Object.assign(sim,e.set)
      }
      touch.update()
      const sheet=[...root.querySelectorAll('.sheet')].find(e=>!e.hidden)?.id.slice(6)??''
      const has=(el,c)=>el.classList.contains(c)?1:0
      const cues=[...root.querySelector('.context').children].map(e=>e.id)
      e.want=[calls.splice(0).join(','),sim.notch,has(root,'awake'),has(lever,'gripped'),has(lever,'arming'),sheet,cues.join(',')].join('|')
      events.push(e)
    }
    runs.push(events)
    // Send every button home before the next run.
    Object.assign(sim,{phase:'closed',ato:false,atoAvailable:false,reverser:1});touch.update()
    touch.dispose()
  }
  return runs
}
try{
  const names=gestures?['hud-stop']:Object.keys(variants).filter(n=>!argv.length||argv.includes(n))
  for(const name of names){
    const context=await browser.newContext({viewport:{width:393,height:852},deviceScaleFactor:2,locale:'ko-KR',timezoneId:'Asia/Seoul',
      serviceWorkers:'block',reducedMotion:'reduce',hasTouch:true,isMobile:true})
    const page=await context.newPage(),cdp=await context.newCDPSession(page)
    page.setDefaultTimeout(180000)
    page.on('pageerror',e=>console.log('  page error',e.message))
    await page.route('**/*',route=>{
      const path=decodeURIComponent(new URL(route.request().url()).pathname)
      const reply=(body,type)=>route.fulfill({body,contentType:types[type]??'application/octet-stream'})
      if(path==='/')return reply(shell,'html')
      if(path==='/ui.js')return reply(code,'js')
      if(path==='/states.js')return reply(readFileSync(join(here,'../js/ui/states.js')),'js')
      const file=path.startsWith('/fonts/')?join(root,'node_modules',path.slice(7)):join(root,'public',path)
      return existsSync(file)?reply(readFileSync(file),path.split('.').at(-1)):route.fulfill({status:404,body:''})
    })
    await page.addInitScript(now=>{
      const RealDate=Date
      window.Date=class extends RealDate{constructor(...a){if(a.length)super(...a);else super(now)}}
      window.Date.now=()=>now
      localStorage.setItem('seoul:install-guide:v1','1')
      localStorage.setItem('ts:prefs:v1',JSON.stringify({muted:true,quality:'high',light:'real',time:'12:00',weather:'clear'}))
      window.__metalStyle=text=>{const e=document.createElement('style');e.textContent=text;document.head.append(e)}
    },Date.parse('2026-03-20T12:00:00+09:00'))
    await page.goto('http://ui.test/')
    await page.waitForSelector('#drive')
    await page.evaluate(()=>document.fonts.ready)
    await page.evaluate(n=>__states[n](),bases[name]??name)
    await page.addStyleTag({content:`*,:before,:after{transition:none!important;animation:none!important}
      html,body,#app,#game{background:none!important}#view,#toast{visibility:hidden!important}`})
    if(gestures){
      const state=await page.evaluate(`(${trip})()`)
      // The gestures use nothing of the route but its existence.
      const {stations}=state.journey,here=state.trip.current
      state.journey.stations=stations.slice(here,here+2);state.journey.calls=[0,1];state.journey.service=null
      state.journey.changes=[]
      Object.assign(state.trip,{current:0,target:1,position:stations[here].d})
      const runs=await page.evaluate(record)
      writeFileSync(out,JSON.stringify({...state,runs}).replaceAll('],[','],\n[')+'\n')
      await context.close();break
    }
    for(const [variant,step] of Object.entries(variants[name])){
      if(step)await page.evaluate(step=>{
        const g=__metalGame,s=g.sim,game=document.querySelector('#game'),driver=document.querySelector('#driver')
        eval(step);document.querySelector('#toast').hidden=true
      },step)
      for(const [device,width,height,[top,right,bottom,left]] of devices){
        await page.setViewportSize({width,height})
        await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:{top,right,bottom,left,topMax:top,rightMax:right,bottomMax:bottom,leftMax:left}})
        await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
        const dir=join(out,device),file=join(dir,name.slice(4)+(variant?'-'+variant:''))
        mkdirSync(dir,{recursive:true})
        const data=await page.evaluate(`(()=>{const game=document.querySelector('#game'),driver=document.querySelector('#driver');return {
          ...(${trip})(),boxes:__measure()}})()`)
        writeFileSync(file+'.json',JSON.stringify({size:[width,height],insets:[top,right,bottom,left],...data}))
        if(process.env.STYLES)writeFileSync(file+'.styles.json',JSON.stringify(await page.evaluate(styles),null,0))
        await page.screenshot({path:file+'.png',omitBackground:true})
      }
      console.log(name,variant)
    }
    await context.close()
  }
}finally{await browser.close()}
