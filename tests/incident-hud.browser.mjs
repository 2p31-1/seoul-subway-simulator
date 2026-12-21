// Run against npm run dev with node tests/incident-hud.browser.mjs.
import assert from 'node:assert/strict'
import {existsSync} from 'node:fs'
import {chromium,devices} from 'playwright'

const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader','--mute-audio']
})
const errors=[]
async function check(options,light,cause,reason){
  const page=await browser.newPage(options)
  const capture=async name=>{
    if(process.env.CAPTURE)await page.screenshot({path:'.cache/incident-'+cause+'-'+name+'.jpg',quality:90})
  }
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.addLocatorHandler(page.locator('#install-seoul[open]'),()=>page.click('#install-dismiss'))
  await page.addInitScript(light=>localStorage.setItem('ts:prefs:v1',JSON.stringify({
    light,weather:'clear',quality:'low',muted:true
  })),light)
  await page.routeWebSocket(/.*/,()=>{})
  // Use real game frames at fixed times, including the end-of-trip transition.
  await page.route(/\/src\/game\.ts(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:await response.text()+`
      const begin=Game.prototype.begin
      Game.prototype.begin=function(){
        begin.call(this)
        cancelAnimationFrame(this.raf)
        window.trip=this
      }`})
  })
  const route=cause==='buffer'?'Kd&station=신포':cause==='overspeed'?'K1&station=대방':'K1&station=노량진'
  await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+'/?route='+route)
  await page.click('#drive')
  await page.waitForSelector('#loading[hidden]',{state:'attached',timeout:90000})
  const limits=await page.evaluate(cause=>{
    const {sim,hud,world}=window.trip
    sim.phase='driving'
    sim.doors=0
    sim.position=sim.current.d+(cause==='overspeed'?118:cause==='collision'?310:100)
    sim.speed=(sim.derailLimit+22)/3.6
    sim.overLimit=sim.velocity>sim.lineSpeed
    sim.derailRisk=.68
    window.trip.host.branch?.(sim)
    hud.update(1)
    world.render()
    return {curve:sim.derailLimit,line:sim.lineSpeed,speed:sim.velocity}
  },cause)
  if(cause==='overspeed')assert.ok(limits.curve<limits.speed&&limits.speed<limits.line)
  assert.equal(await page.locator('#limit').innerText(),String(limits.curve))
  assert.ok(Number(await page.locator('#ideal').innerText())<=limits.curve)
  const warning=page.locator('#state-pill.derail-risk')
  assert.equal(await warning.innerText(),'감속 · 탈선 위험')
  assert.equal(await warning.evaluate(el=>el.style.getPropertyValue('--risk')),'68%')
  assert.deepEqual(await warning.evaluate(el=>{
    const r=el.getBoundingClientRect()
    return [...document.querySelectorAll('.trip-context,.game-buttons,.speedo,.console,.views,.touch-cab #driver')].filter(other=>{
      const b=other.getBoundingClientRect()
      return r.left<b.right&&r.right>b.left&&r.top<b.bottom&&r.bottom>b.top
    }).map(other=>other.className)
  }),[])
  await capture('risk')
  const record=await page.evaluate(cause=>{
    const {sim,hud}=window.trip
    sim.derailRisk=0
    hud.update(1)
    if(document.querySelector('.derail-risk'))throw Error('warning still visible')
    if(document.querySelector('#limit').textContent!==String(sim.lineSpeed))throw Error('line speed missing')
    if(cause==='buffer'){
      if(!sim.buffer||sim.final!==sim.target)throw Error('Expected the final approach to Incheon')
      sim.position=sim.buffer-.2
      sim.speed=9
      sim.step(.1)
    }else if(cause==='overspeed'){
      sim.derailRisk=.9999
      sim.step(.01)
    }else{
      const world=window.trip.world,lead=world.train.cars[0],other=world.traffic.cars[0]
      other.position.copy(lead.position)
      other.quaternion.copy(lead.quaternion)
      other.translateZ(-world.train.length+1)
      other.rotateY(Math.PI)
      other.visible=true
      world.checkContact()
      if(sim.derailment?.cause!=='collision')throw Error('missing body contact')
    }
    sim.step(1)
    window.trip.frame(window.trip.last)
    cancelAnimationFrame(window.trip.raf)
    return {phase:sim.phase,speed:sim.derailment.speed,limit:sim.derailment.limit,
      segment:sim.current.stop.name+' → '+sim.target.stop.name}
  },cause)
  assert.equal(record.phase,'derailed')
  if(cause!=='buffer')assert.equal(record.limit,cause==='overspeed'?limits.curve:limits.line)
  assert.equal(await page.locator('#heads-up,#hud-return,#pause-layer').evaluateAll(nodes=>nodes.some(n=>n.offsetHeight)),false)
  await capture('slide')
  const contrast=await page.evaluate(()=>{
    const w=window.trip.world
    const canvas=document.createElement('canvas')
    canvas.width=96;canvas.height=54
    const ctx=canvas.getContext('2d')
    w.render()
    ctx.drawImage(w.renderer.domElement,0,0,96,54)
    const rgba=ctx.getImageData(0,0,96,54).data
    const values=rgba.filter((_,i)=>i%4===1)
    return Math.max(...values)-Math.min(...values)
  })
  assert.ok(contrast>34,cause+' camera obstructed, contrast '+contrast)
  await page.evaluate(()=>{
    const t=window.trip
    t.sim.step(t.sim.derailment.duration)
    t.frame(t.last)
    cancelAnimationFrame(t.raf)
  })
  const report=page.locator('.incident-report')
  assert.equal(await report.locator('h2').innerText(),'탈선으로 운행 종료')
  assert.ok((await report.locator('.incident-route').textContent()).includes(record.segment))
  assert.deepEqual(await report.locator('dd').allTextContents(),[reason,record.speed.toFixed(1)+' km/h',record.limit+' km/h'])
  assert.deepEqual(await report.locator('button').evaluateAll(nodes=>nodes.map(b=>b.dataset.act)),['rewind','restart','exit'])
  assert.ok(await report.evaluate(el=>el.scrollHeight<=el.clientHeight&&el.scrollWidth<=el.clientWidth))
  await capture('report')
  const action=cause==='buffer'?'restart':'exit'
  const button=report.locator('[data-act='+action+']')
  if(options.hasTouch)await button.tap()
  else await button.click()
  await report.waitFor({state:'hidden'})
  if(action==='restart')await page.waitForFunction(()=>window.trip?.stage==='on'&&!window.trip.sim.derailment)
  await page.close()
}
try{
  await check({viewport:{width:1366,height:768}},'day','overspeed','제한속도 초과')
  await check({...devices['iPhone 13'],deviceScaleFactor:1},'night','collision','열차 충돌')
  await check({...devices['Pixel 5'],deviceScaleFactor:1,viewport:{width:568,height:320}},'day','buffer','차막이 충돌')
  assert.deepEqual(errors,[])
  console.log('Incident HUD passed · daytime desktop, night portrait and compact landscape')
}finally{await browser.close()}
