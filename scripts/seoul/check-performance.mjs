// Run against the dev server or preview. Keep one document alive across all trips.
// QUALITY=low ROUNDS=3 FRAMES=60 node scripts/seoul/check-performance.mjs > outputs/perf.jsonl
import assert from 'node:assert/strict'
import {chromium} from 'playwright'

const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
const quality=process.env.QUALITY||'low'
const rounds=Number(process.env.ROUNDS||3),frames=Number(process.env.FRAMES||60)
assert.ok(['low','high','auto'].includes(quality))
assert.ok(Number.isInteger(rounds)&&rounds>0&&Number.isInteger(frames)&&frames>0)
const viewport={width:1280,height:800}
const log=row=>console.log(JSON.stringify(row))
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
try{
  const page=await browser.newPage({viewport,locale:'ko-KR'})
  const cdp=await page.context().newCDPSession(page)
  const errors=[]
  page.on('pageerror',error=>errors.push(error.message))
  page.on('console',msg=>{if(msg.type()==='error')errors.push(msg.text().slice(0,500))})
  page.setDefaultTimeout(90000)
  await page.routeWebSocket(/.*/,()=>{}) // Keep Vite hot reload out of long runs.
  await page.addInitScript(quality=>{
    localStorage.setItem('ts:prefs:v1',JSON.stringify({quality,light:'day',weather:'clear',muted:true}))
    // Observe Three.js without retaining the scene or wrapping individual draw calls.
    window.__THREE_DEVTOOLS__=new EventTarget()
    window.renderers=[]
    window.__THREE_DEVTOOLS__.addEventListener('observe',({detail})=>{
      if(detail.isWebGLRenderer)window.renderers.push(new WeakRef(detail))
    })
  },quality)
  await page.goto(base)
  await page.locator('#s-map').waitFor()
  log({type:'config',chrome:browser.version(),viewport,quality,rounds,frames})
  async function memory(){
    await cdp.send('HeapProfiler.collectGarbage')
    const {usedSize,backingStorageSize}=await cdp.send('Runtime.getHeapUsage')
    const {nodes,jsEventListeners}=await cdp.send('Memory.getDOMCounters')
    const renderers=await page.evaluate(()=>{
      window.renderers=window.renderers.filter(ref=>ref.deref())
      return window.renderers.length
    })
    return {heapMiB:+(usedSize/2**20).toFixed(2),backingMiB:+(backingStorageSize/2**20).toFixed(2),nodes,jsEventListeners,renderers}
  }
  log({type:'initial',...await memory()})
  for(let round=1;round<=rounds;round++)for(const [route,station] of [['K1','용산'],['K2','강남']]){
    const trip={round,route,station}
    await page.click('[data-key='+route+']')
    const index=await page.locator('#station option').filter({hasText:new RegExp('　'+station+'$')}).getAttribute('value')
    await page.selectOption('#station',index)
    assert.equal(await page.inputValue('#route'),route)
    const start=performance.now()
    await page.click('#drive')
    await page.locator('#loading[hidden]').waitFor({state:'attached'})
    assert.deepEqual(errors,[])
    // waitForSelector retains an ElementHandle for every discarded WebGL canvas.
    await page.locator('#view').waitFor()
    const loadMs=Math.round(performance.now()-start)
    const gpu=await page.evaluate(()=>{
      const renderer=window.renderers.at(-1)?.deref()
      if(renderer?.domElement!==document.querySelector('#view'))throw Error('Missing active WebGL renderer')
      const gl=renderer.getContext(),ext=gl.getExtension('WEBGL_debug_renderer_info')
      return gl.getParameter(ext?.UNMASKED_RENDERER_WEBGL??gl.RENDERER)
    })
    log({type:'start',...trip,loadMs,gpu})
    let step=0
    async function sample(view,weather){
      assert.equal(await page.getAttribute('[data-view='+view+']','aria-pressed'),'true')
      const result=await page.evaluate(async frames=>{
        const r=window.renderers.at(-1).deref()
        const tick=()=>new Promise(resolve=>requestAnimationFrame(resolve))
        // Measure rAF intervals after warmup, not GPU time or input latency.
        for(let i=0;i<10;i++)await tick()
        let last=await tick(),previous=r.info.render.frame
        const times=[]
        for(let i=0;i<frames;i++){
          const t=await tick()
          if(r.info.render.frame===previous||r.getContext().isContextLost())throw Error('Rendering stalled or paused')
          previous=r.info.render.frame
          times.push(t-last);last=t
        }
        times.sort((a,b)=>a-b)
        const p=q=>+times[Math.ceil(q*frames)-1].toFixed(2)
        const {calls,triangles}=r.info.render // Film resets info before the main scene and post-processing.
        const {width,height}=r.domElement
        return {p50Ms:p(.5),p95Ms:p(.95),maxMs:p(1),over34ms:times.filter(t=>t>34).length,
          width,height,calls,triangles,...r.info.memory,programs:r.info.programs.length}
      },frames)
      log({type:'frames',...trip,step:++step,view,weather,...result})
    }
    await sample('cab','clear')
    await page.keyboard.press('2')
    await sample('passenger','clear')
    await page.keyboard.press('4')
    await sample('exterior','clear')
    for(const weather of ['rain','snow','clear']){
      await page.keyboard.press('p')
      await page.click('[data-act=settings]')
      const selector='[data-weather='+weather+']'
      await page.click(selector)
      assert.equal(await page.getAttribute(selector,'aria-pressed'),'true')
      await page.click('#env-done')
      await page.keyboard.press('p')
      await sample('exterior',weather)
    }
    await page.keyboard.press('1')
    await sample('cab','clear')
    await page.keyboard.press('p')
    await page.click('[data-act=exit]')
    await page.locator('#s-map').waitFor()
    assert.equal(await page.locator('#view').count(),0)
    log({type:'exit',...trip,...await memory()})
    assert.deepEqual(errors,[])
  }
}finally{await browser.close()}
