// Chromium reference of the interface bundle: boxes of every element and
// text line, plus a screenshot, for each state and viewport.
//   node scripts/ui-reference.mjs OUT [state...] [--size 1440x810,1024x700] [--touch]
import {chromium} from 'playwright'
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {bundleUi} from './ui.mjs'

const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,'../../..')
const argv=process.argv.slice(2),out=argv.shift()
const option=(name,value)=>{const i=argv.indexOf(name);return i<0?value:argv.splice(i,2)[1]}
const flag=name=>{const i=argv.indexOf(name);if(i>=0)argv.splice(i,1);return i>=0}
const sizes=option('--size','1440x810').split(',').map(s=>s.split('x').map(Number))
const scale=Number(option('--scale','1')),touch=flag('--touch')
const statesFile=join(here,'../js/ui/states.js')
const {code}=await bundleUi()
const types={js:'text/javascript',css:'text/css',html:'text/html',json:'application/json',svg:'image/svg+xml',webp:'image/webp',png:'image/png',woff2:'font/woff2',wasm:'application/wasm'}
const shell=readFileSync(join(root,'index.html'),'utf8')
  .replace('</head>','<link rel="stylesheet" href="/fonts/@fontsource-variable/inter/index.css"><link rel="stylesheet" href="/fonts/@fontsource/barlow-condensed/600.css"></head>')
  .replace(/<script[^]*<\/script>/,`<script src="/states.js"></script><script src="/ui.js"></script>`)
const browser=await chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--force-color-profile=srgb','--hide-scrollbars','--disable-gpu']})
try{
  for(const [width,height] of sizes){
    const dir=join(out,width+'x'+height+(touch?'-touch':'')+(scale===1?'':'@'+scale))
    mkdirSync(dir,{recursive:true})
    const open=async()=>{
      const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:scale,locale:'ko-KR',timezoneId:'Asia/Seoul',
        serviceWorkers:'block',reducedMotion:'reduce',hasTouch:touch,isMobile:touch})
      const page=await context.newPage()
      page.setDefaultTimeout(180000)
      page.on('pageerror',e=>console.log('  page error',e.message))
      await page.route('**/*',route=>{
        const path=decodeURIComponent(new URL(route.request().url()).pathname)
        const reply=(body,type)=>route.fulfill({body,contentType:types[type]??'application/octet-stream'})
        if(path==='/')return reply(shell,'html')
        if(path==='/ui.js')return reply(code,'js')
        if(path==='/states.js')return reply(readFileSync(statesFile),'js')
        const file=path.startsWith('/fonts/')?join(root,'node_modules',path.slice(7)):join(root,'public',path)
        return existsSync(file)?reply(readFileSync(file),path.split('.').at(-1)):route.fulfill({status:404,body:''})
      })
      await page.addInitScript(now=>{
        Date.now=()=>now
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
      return page
    }
    let page=await open()
    const names=await page.evaluate(()=>Object.keys(__states))
    const wanted=argv.length?names.filter(n=>argv.some(a=>a.endsWith('*')?n.startsWith(a.slice(0,-1)):a===n)):names
    for(const name of wanted){
      page??=await open()
      try{
        await page.evaluate(n=>__states[n](),name)
        await page.evaluate(()=>document.fonts.ready)
        await page.waitForTimeout(250)
        writeFileSync(join(dir,name+'.json'),JSON.stringify(await page.evaluate(()=>__measure())))
        await page.screenshot({path:join(dir,name+'.png')})
        if(flag.html??process.env.HTML)writeFileSync(join(dir,name+'.html'),await page.content())
        console.log(dir.split('/').at(-1),name)
      }catch(e){console.log(name,'FAILED',e.message)}
      await page.context().close();page=undefined
    }
    await page?.context().close()
  }
}finally{await browser.close()}
