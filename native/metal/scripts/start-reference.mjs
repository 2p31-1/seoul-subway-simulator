// Chromium reference for the native start screen and sheets
// (src/ui/native/start and sheet): pictures, boxes and what was chosen.
//   node scripts/start-reference.mjs OUT [state...] [--size 1440x810,1440x900@2]
// --phones takes the sizes and safe areas of some phones instead, and
// --phones --webkit measures their boxes in the WebKit of this Mac, without
// pictures; webkit-distance.mjs compares the two.
// OUT/catalog.json lists every line and stop.
import {chromium} from 'playwright'
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {bundleUi} from './ui.mjs'
import {launchWebKit} from './webkit.mjs'
import {boardable,routes,seoulNetwork} from '../../../src/seoul/network.ts'

const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,'../../..')
const argv=process.argv.slice(2),out=argv.shift()
const at=argv.indexOf('--size')
const phones=argv.includes('--phones')&&!!argv.splice(argv.indexOf('--phones'),1)
const apple=argv.indexOf('--webkit'),webkit=phones&&apple>=0&&argv.splice(apple,1).length>0
const sizes=phones?[
  // Safe areas: top, right, bottom, left.
  ['15-p',393,852,[59,0,34,0]],['15-l',852,393,[0,59,21,59]],['se-p',375,667,[20,0,0,0]],['se-l',667,375,[0,0,0,0]],
  ['320-p',320,568,[0,0,0,0]],['mini-p',744,1133,[24,0,20,0]]
].map(([name,width,height,insets])=>({name,width,height,insets,scale:2,touch:true})):(at<0?'1440x810,1440x900@2,1920x1080,1024x700,900x600@2':argv.splice(at,2)[1]).split(',').map(name=>{
  const [size,scale='1']=name.split('@'),[width,height]=size.split('x').map(Number)
  return {name,width,height,scale:Number(scale),insets:[0,0,0,0],touch:false}
})
const net=seoulNetwork(JSON.parse(readFileSync(join(root,'public/data/seoul.json'))))
mkdirSync(out,{recursive:true})
writeFileSync(join(out,'catalog.json'),JSON.stringify(Object.values(net).map(l=>({
  code:l.code,name:l.name,title:routes[l.code][0],color:l.color,operator:l.operator,model:l.model,cars:l.train.count,length:l.length,home:l.home,
  stops:l.stops.map(s=>({name:s.name,en:s.en,code:s.code,x:s.x,y:s.y,d:s.d,boardable:boardable(l.code,s.name)})),path:l.path.map(([x,y])=>[x,y])
}))))
/** Runs of a timetable file, as diagram.rs has them. */
const service=(key,day)=>JSON.parse(gunzipSync(readFileSync(join(root,`public/data/service/${key.slice(0,2)}-${day}.bin`)))).map(([number,kind,corridor,way,calls])=>
  ({number,kind,corridor,way,calls:calls.map(([stop,arrive,depart,,other])=>({stop,arrive:arrive??0,depart:depart??0,other:other??null}))}))
writeFileSync(join(out,'service-K3-0.json'),JSON.stringify(service('K3',0)))
writeFileSync(join(out,'service-K9-0.json'),JSON.stringify(service('K9',0)))

const {code}=await bundleUi()
const types={js:'text/javascript',css:'text/css',html:'text/html',json:'application/json',svg:'image/svg+xml',webp:'image/webp',png:'image/png',woff2:'font/woff2',wasm:'application/wasm'}
const shell=readFileSync(join(root,'index.html'),'utf8')
  .replace('</head>','<link rel="stylesheet" href="/fonts/@fontsource-variable/inter/index.css"><link rel="stylesheet" href="/fonts/@fontsource/barlow-condensed/600.css"></head>')
  .replace(/<script[^]*<\/script>/,`<script src="/states.js"></script><script src="/ui.js"></script>`)
// Start states of js/ui/states.js and what is done on top. Sheets are closed
// and opened again at every size.
const variants={
  select:{'':'',fixed:`$('#start-live').click()`,typing:`$('#start-time').focus()`,
    saved:`$('#saved').hidden=false;$('#go-on time').textContent='20:41 저장';$('#go-on small').textContent='3호선 오금행 · 옥수 → 압구정';$('#locate').click()`,
    // Longer than the card.
    long:`$('#go-on time').textContent='12월 22일 20:41 저장';$('#go-on small').textContent='수인·분당선 왕십리행 · 서울대벤처타운 → 관악산(서울대) 급행';$('#locate').click()`},
  'select-k1':{'':''},'select-k9x':{'':''},'select-ke':{'':''},
  'select-k2':{'':'',back:`$('#direction [data-dir="-1"]').click()`,fit:`$('#fit').click()`,far:`$('#zoom-out').click();$('#zoom-out').click();$('#zoom-out').click()`},
  search:{'':'',text:`const i=$('#sheet input');i.value='가';i.oninput()`,none:`const i=$('#sheet input');i.value='없는 역';i.oninput()`,
    marked:`const i=$('#sheet input');i.value='서울역 133';i.oninput();i.setSelectionRange(2,6);i.focus()`},
  settings:{'':'',more:`$('[data-weather=snow]').click();$('#terrain').click();$('#env-fps').click()`,end:`$('#sheet').scrollTop=1e4`},
  help:{'':''},
  schedule:{'':'',third:`$('.d-list button:nth-child(3)').dispatchEvent(new MouseEvent('mouseenter'))`,booked:`$('.d-list button').click()`}
}
// Scale 2 as on a real screen: Chromium then rounds lines and layers to device
// pixels. With the scale of the developer tools it rounds to whole points, as
// WebKit does on a phone.
const browsers=new Map()
const launch=scale=>chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--force-color-profile=srgb','--hide-scrollbars','--disable-gpu','--force-device-scale-factor='+scale]})
function state(){
  const $=s=>document.querySelector(s),text=s=>$(s)?.textContent??'',dialog=$('#sheet')
  const of=id=>{const e=$(id);return e?.selectedOptions[0]?.textContent??''}
  const list=dialog.open&&$('.s-results')
  return {
    route:$('#route').value,stop:Number($('#station').value),way:Number($('#direction [aria-pressed=true]').dataset.dir),
    car:$('#car-choice').selectedIndex,time:$('#start-time').value,aside:$('.s-layout aside').scrollTop,typing:document.activeElement?.id==='start-time',fixed:$('#start-live').getAttribute('aria-pressed')==='true',clock:text('#kst').slice(0,8),
    booked:$('.s-departure').hidden?{label:text('#schedule'),summary:text('#s-summary'),kind:text('#schedule').split(' ')[3]??''}:null,
    saved:$('#saved').hidden?null:{place:text('#go-on small'),when:text('#go-on time')},
    sheet:!dialog.open?null:$('#environment')?'settings':$('#diagram')?'timetable':$('.s-results')?'search':'help',
    scrolled:dialog.open?dialog.scrollTop:0,
    query:$('#sheet input[placeholder]')?.value??'',
    marked:(i=>i&&document.activeElement===i&&i.selectionStart<i.selectionEnd?[i.selectionStart,i.selectionEnd]:null)($('#sheet input[placeholder]')),
    table:$('#diagram')&&dialog.open?{title:text('#sheet h2'),kind:of('#service-kind'),time:$('#sheet input[type=time]').value,
      active:[...list.querySelectorAll('button')].findIndex(b=>b.getAttribute('aria-current')==='true'),
      rows:[...list.querySelectorAll('button')].map(b=>({time:b.children[0].textContent,kind:b.children[1].textContent,local:!b.children[1].className,text:b.children[2].textContent,number:b.children[3].textContent}))}:null,
    settings:$('#environment')&&dialog.open?{light:of('#light'),time:$('#scene-time').value,quality:of('#quality'),volume:Number($('#volume').value),
      weather:[...document.querySelectorAll('[data-weather]')].findIndex(b=>b.getAttribute('aria-pressed')==='true'),
      on:[...document.querySelectorAll('#environment input[role=switch]')].filter(e=>e.checked).map(e=>e.id)}:null
  }
}
try{
  for(const name of Object.keys(variants).filter(n=>!argv.length||argv.includes(n)))for(const {name:size,width,height,scale,insets,touch} of sizes){
    // The map keeps its place only as long as the window keeps its size.
    const real=touch?1:scale
    if(!browsers.has(real))browsers.set(real,webkit?launchWebKit():await launch(real))
    const context=await browsers.get(real).newContext({...(touch?{viewport:{width,height},deviceScaleFactor:scale,hasTouch:true,isMobile:true}:{viewport:null}),
      locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
    const page=await context.newPage(),cdp=await context.newCDPSession(page),[top,right,bottom,left]=insets
    if(!touch)await cdp.send('Emulation.setDeviceMetricsOverride',{width,height,deviceScaleFactor:0,mobile:false})
    if(touch)await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:{top,right,bottom,left,topMax:top,rightMax:right,bottomMax:bottom,leftMax:left}})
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
      localStorage.setItem('ts:prefs:v1',JSON.stringify({muted:true,quality:'high',light:'real',weather:'clear'}))
      window.__metalStyle=text=>{const e=document.createElement('style');e.textContent=text;document.head.append(e)}
      // Where the map looks, from its own drawing commands.
      const place=CanvasRenderingContext2D.prototype.scale
      CanvasRenderingContext2D.prototype.scale=function(x,y){if(this.canvas.id==='s-map')window.__map={zoom:x,x:this.getTransform().e/devicePixelRatio,y:this.getTransform().f/devicePixelRatio};return place.call(this,x,y)}
    },Date.parse('2026-03-20T12:00:00+09:00'))
    await page.goto('http://ui.test/')
    await page.waitForSelector('#drive')
    await page.evaluate(()=>document.fonts.ready)
    // The web build puts font-variant-numeric before the font of these rules,
    // which resets it.
    await page.addStyleTag({content:`.dial strong,#kst,.touch-cab #kmh{font-variant-numeric:normal!important}*,:before,:after{transition:none!important;animation:none!important}#toast{visibility:hidden!important}#install-help{display:none!important}`})
    await page.evaluate(n=>__states[n](),name)
    for(const [variant,step] of Object.entries(variants[name])){
      if(step)await page.evaluate(step=>{const $=s=>document.querySelector(s);eval(step);if(!step.endsWith('.focus()'))document.activeElement?.blur?.()},step)
      await page.waitForTimeout(400)
      const dir=join(out,size),file=join(dir,name+(variant?'-'+variant:''))
      mkdirSync(dir,{recursive:true})
      const data=await page.evaluate(`({...(${state})(),map:window.__map,art:document.querySelector('#s-vehicle img').getAttribute('src').split('/').at(-1),boxes:__measure()})`)
      writeFileSync(file+'.json',JSON.stringify({size:[width,height,scale],insets,touch,...data}))
      if(touch){if(!webkit)await page.screenshot({path:file+'.png'})}
      else{
        // Playwright's own screenshot would put its viewport back.
        const {data:png}=await cdp.send('Page.captureScreenshot',{format:'png'})
        writeFileSync(file+'.png',Buffer.from(png,'base64'))
      }
    }
    console.log(size,name)
    await context.close()
  }
}finally{for(const browser of browsers.values())await browser.close()}
