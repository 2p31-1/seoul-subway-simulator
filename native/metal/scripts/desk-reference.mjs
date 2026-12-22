// Chromium reference for the native desktop interface (src/ui/native):
// boxes, transparent pictures and the trip behind each state.
//   node scripts/desk-reference.mjs OUT [state...] [--size 1440x810,1440x900@2]
//     [--behind FOLDER]  with FOLDER/<size>.png in place of the scene, opaque
import {chromium} from 'playwright'
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {rolldown} from 'rolldown'
import {bundleUi} from './ui.mjs'

const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,'../../..')
const argv=process.argv.slice(2),out=argv.shift()
const at=argv.indexOf('--size')
const sizes=(at<0?'1440x810,1440x900@2,1920x1080,1024x700,900x600@2':argv.splice(at,2)[1]).split(',').map(name=>{
  const [size,scale='1']=name.split('@'),[width,height]=size.split('x').map(Number)
  return {name,width,height,scale:Number(scale)}
})
const from=argv.indexOf('--behind'),behind=from<0?null:argv.splice(from,2)[1]
const {code}=await bundleUi()
// The interface is bundled without sound, but the station PA writes on it.
const voice=await rolldown({input:join(root,'src/seoul/announcement.ts'),cwd:root,logLevel:'silent'})
const pa=(await voice.generate({format:'iife',name:'__pa',codeSplitting:false})).output[0].code
await voice.close()
const types={js:'text/javascript',css:'text/css',html:'text/html',json:'application/json',svg:'image/svg+xml',webp:'image/webp',png:'image/png',woff2:'font/woff2',wasm:'application/wasm'}
const shell=readFileSync(join(root,'index.html'),'utf8')
  .replace('</head>','<link rel="stylesheet" href="/fonts/@fontsource-variable/inter/index.css"><link rel="stylesheet" href="/fonts/@fontsource/barlow-condensed/600.css"></head>')
  .replace(/<script[^]*<\/script>/,`<script src="/states.js"></script><script src="/pa.js"></script><script src="/ui.js"></script>`)

// States of js/ui/states.js, or more of the same, with what is done on top
// of each. Variants run in order on one page.
const captions=state=>({state,
  ...Object.fromEntries(['close','approach'].map(name=>[name,`say('${name}')`])),
  long:`say('depart','이번 역은 동대문역사문화공원, 동대문역사문화공원역입니다. 내리실 문은 오른쪽입니다. 2호선이나 4호선으로 갈아타실 고객께서는 이번 역에서 내리시기 바랍니다.','This stop is Dongdaemun History & Culture Park. The doors are on your right. You can transfer to Line 2 or Line 4.')`
})
const variants={
  'hud-stop':{'':'',dispatch:`g.action('dispatch')`,window:`g.hud.view('window',9,true)`,'long-name':`g.hud.view('cab');s.phase='driving';s.speed=15;s.position+=300;s.target.stop={...s.target.stop,name:'동대문역사문화공원'};g.hud.update(4)`},
  'hud-run':{'':'',emergency:`s.setNotch(-9);g.hud.update(1)`},
  'hud-brake':{'':'',regen:`s.brakes.regen=.353;s.brakes.air=.004;g.hud.update(1)`,
    cut:`s.brakes.cutOut=true;s.brakes.regen=0;s.autoDoors=s.foglight=true;s.driverAssist=true;g.hud.update(1)`},
  'hud-drone':{'':'',free:`g.hud.view('free')`},
  'hud-glide':{'':''},
  'hud-doors':{'':'',ato:`s.phase='driving';s.doors=0;s.speed=15;s.position+=300;s.ato=true;g.hud.update(1)`,
    ready:`s.ato=false;s.speed=0;s.position=s.current.d;s.phase='closed';g.hud.update(1)`,
    buzzer:`s.buzzer=3.2;g.hud.update(1)`,neutral:`s.buzzer=0;s.reverser=0;g.hud.update(1)`,
    back:`s.reverser=-1;s.position+=4;s.speed=1;s.phase='driving';g.hud.update(1)`},
  'hud-branch':{'':''},
  'hud-changeover':{'':'',
    notice:`s.changeover.active={power:'AC'};s.changeover.power='DC';s.changeover.notice='절연구간 예고 · AC 전환';s.changeover.location='남태령~선바위';s.changeover.distance=249.5;g.hud.update(1)`,
    blocked:`s.changeover.tractionBlocked=true;s.changeover.notice='AC 전환 필요';s.changeover.distance=0;g.hud.update(1)`},
  'hud-passenger':{'':''},'hud-ride':{'':''},'hud-score':{'':''},'hud-risk':{'':''},'hud-missed':{'':''},'hud-fps':{'':''},'hud-hidden':{'':''},
  'hud-caption':captions('hud-doors'),'hud-caption-ride':captions('hud-ride'),
  pause:{'':''},stops:{'':''},finish:{'':''},incident:{'':''},
  'hud-replay':{'':'',above:`g.hud.view('top')`}
}
// Scale 2 as on a real screen: Chromium then rounds lines and layers to device
// pixels. With the scale of the developer tools it rounds to whole points.
const browsers=new Map()
const start=scale=>chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--force-color-profile=srgb','--hide-scrollbars','--disable-gpu','--force-device-scale-factor='+scale]})

/** The trip in the form of src/ui/touch/trip.rs. */
function trip(){
  const g=__metalGame,s=g.sim,c=s.course,line=c.line,hud=g.hud
  const service=s.plan.service,by=(o,f)=>Object.fromEntries(Object.entries(o??{}).filter(([,v])=>v!=null).map(([k,v])=>[k,f(v)]))
  const b=s.brakes,ch=s.changeover,fault=s.derailment
  const text=q=>document.querySelector(q)?.textContent??''
  const from=s.calls[0].d,total=Math.max(.01,s.final.d-from)
  return {
    journey:{
      line:{code:line.code,name:text('.trip-name'),short:text('.trip-title .badge'),color:line.color,cars:line.train.count,
        twin:text('#handle-layout')==='투핸들',operator:text('#hud-operator').slice(text('.operator-symbol').length),model:line.model},
      stations:c.stations.map(p=>({i:p.i,name:p.stop.name,d:p.d,doorSide:c.doorSide(p),code:p.stop.code,depth:p.platformDepth??null,level:c.frame(p.d).y})),
      calls:s.calls.map(p=>p.index),
      service:service?{times:by(service.times,v=>({arrive:v[1]??0,depart:v[2]??0,other:v[4]??null})),passes:by(service.passTimes,v=>v)}:null,
      changeover:!!ch,changes:hud.guide?.profile??[],
      levels:Array.from({length:181},(_,i)=>c.frame(from+total*i/180).y),
      origin:s.plan.line.stops[s.plan.start].name,
      train:s.plan.service&&s.plan.train?s.plan.train.number+' · '+s.plan.train.type:null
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
      brakes:{regen:b.regen,air:b.air,cutOut:b.cutOut},results:s.results.map(r=>({name:r.name,error:r.error,score:r.score,automatic:!!r.automatic})),
      distance:s.distanceTravelled,grade:c.grade(s.position),level:c.frame(s.position).y,
      fault:fault?{cause:fault.cause,position:fault.position,speed:fault.speed,limit:fault.limit}:null
    },
    show:{
      view:hud.shown[0],dispatch:document.querySelector('#desk-view')?.getAttribute('aria-pressed')==='true',car:hud.shown[1],seated:hud.shown[2],hidden:hud.hidden,
      rate:parseInt(text('#time-rate')),muted:true,fps:document.querySelector('#fps').hidden?null:text('#fps'),
      score:!document.querySelector('#leg-score').hidden,
      caption:document.querySelector('#heads-up>.glass[role=status]')?.textContent??'',
      branches:[...document.querySelectorAll('#branch-choice button')].map(b=>b.textContent),
      glide:{speed:g.world.glide.speed,height:g.world.glide.height,boost:g.world.glide.boost,boosting:g.world.glide.boosting},
      fullscreen:true,lefty:false,
      layer:!document.querySelector('#pause-layer').hidden?fault?'incident':document.querySelector('#pause-layer [data-act=turn]')?'finish':'pause':
        !document.querySelector('#route-layer').hidden?'route':null
    }
  }
}
try{
  const names=Object.keys(variants).filter(n=>!argv.length||argv.includes(n))
  // A page for each size: text in layers which were resized or rescaled
  // stays up to a pixel away from its place.
  for(const name of names)for(const {name:size,width,height,scale} of sizes){
    if(!browsers.has(scale))browsers.set(scale,await start(scale))
    const context=await browsers.get(scale).newContext({viewport:null,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
    const page=await context.newPage(),cdp=await context.newCDPSession(page)
    page.setDefaultTimeout(180000)
    await cdp.send('Emulation.setDeviceMetricsOverride',{width,height,deviceScaleFactor:0,mobile:false})
    page.on('pageerror',e=>console.log('  page error',e.message))
    await page.route('**/*',route=>{
      const path=decodeURIComponent(new URL(route.request().url()).pathname)
      const reply=(body,type)=>route.fulfill({body,contentType:types[type]??'application/octet-stream'})
      if(path==='/')return reply(shell,'html')
      if(path==='/ui.js')return reply(code,'js')
      if(path==='/pa.js')return reply(pa,'js')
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
    const {state=name,...steps}=variants[name]
    await page.evaluate(n=>__states[n](),state)
    // The web build puts font-variant-numeric before the font of these rules,
    // which resets it.
    await page.addStyleTag({content:`.dial strong,#kst,.touch-cab #kmh{font-variant-numeric:normal!important}*,:before,:after{transition:none!important;animation:none!important}
      html,body,#app,#game{background:none!important}#view,#toast{visibility:hidden!important}`})
    for(const [variant,step] of Object.entries(steps)){
      if(step)await page.evaluate(step=>{
        const g=__metalGame,s=g.sim
        const say=(name,ko,en)=>{
          const b=__pa.bulletin(name,s,4),p=globalThis.__station??=new __pa.StationPA
          p.stop()
          p.showCaption('ko',ko??b.ko,1e6);p.showCaption('en',en??(b.en||'Doors closing.'),1e6)
        }
        eval(step);document.querySelector('#toast').hidden=true
      },step)
      if(behind)await page.evaluate(async url=>{
        const image=new Image();image.src=url;await image.decode()
        document.body.style.cssText=`background:url(${url}) 0 0/100% 100%!important`
      },'data:image/png;base64,'+readFileSync(join(behind,size+'.png'),'base64'))
      await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
      const dir=join(out,size),file=join(dir,name+(variant?'-'+variant:''))
      mkdirSync(dir,{recursive:true})
      const data=await page.evaluate(`({...(${trip})(),boxes:__measure()})`)
      writeFileSync(file+'.json',JSON.stringify({size:[width,height,scale],...data}))
      // Playwright's own screenshot would put its viewport back.
      await cdp.send('Emulation.setDefaultBackgroundColorOverride',{color:{r:0,g:0,b:0,a:0}})
      const {data:png}=await cdp.send('Page.captureScreenshot',{format:'png'})
      writeFileSync(file+'.png',Buffer.from(png,'base64'))
      console.log(size,name,variant)
    }
    await context.close()
  }
}finally{for(const browser of browsers.values())await browser.close()}
