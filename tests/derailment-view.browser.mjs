// Run against npm run dev with node tests/derailment-view.browser.mjs.
import assert from 'node:assert/strict'
import {existsSync} from 'node:fs'
import {chromium,devices} from 'playwright'

const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader','--mute-audio',...(process.env.ANGLE?['--use-angle='+process.env.ANGLE]:[])]
})
const errors=[]
async function check(name,options){
  const page=await browser.newPage({...options,locale:'ko-KR'})
  const capture=async part=>{if(process.env.CAPTURE)await page.screenshot({path:process.env.CAPTURE+'/'+name+'-'+part+'.jpg',quality:90})}
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.addLocatorHandler(page.locator('#install-seoul[open]'),()=>page.click('#install-dismiss'))
  await page.addInitScript(()=>localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day',weather:'clear',quality:'low',muted:true})))
  await page.routeWebSocket(/.*/,()=>{})
  await page.route(/\/src\/game\.ts(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:await response.text()+`
      const begin=Game.prototype.begin
      Game.prototype.begin=function(){begin.call(this);window.trip=this}`})
  })
  await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+'/?route=K1&station=동두천중앙')
  await page.click('#drive')
  await page.waitForSelector('#loading[hidden]',{state:'attached',timeout:90000})
  await page.waitForFunction(()=>window.trip?.stage==='on')
  await page.evaluate(()=>{
    const {sim}=window.trip
    sim.phase='driving';sim.doors=0;sim.buzzer=0;sim.position=sim.current.d+400;sim.speed=90/3.6;sim.notch=3
    window.took=[]
    const world=window.trip.world,render=world.render.bind(world)
    world.render=(...a)=>{const t=performance.now();render(...a);window.took.push(performance.now()-t)}
  })
  // Long enough to go back to.
  await page.waitForFunction(()=>window.trip.past.length>=4)
  const before=await page.evaluate(()=>{
    const {sim}=window.trip,at=sim.position
    window.took.length=0
    sim.derail('overspeed',0,1)
    return at
  })
  const box=page.locator('#incident-tools')
  await box.locator('.incident-corner').waitFor()
  const buttons=await box.locator('button').evaluateAll(list=>list.filter(b=>b.offsetHeight).map(b=>{
    const r=b.getBoundingClientRect()
    return {text:b.innerText.trim(),x:r.left,y:r.top,right:r.right,bottom:r.bottom,w:r.width,h:r.height}
  }))
  const size=page.viewportSize(),least=options.hasTouch?44:24
  assert.ok(buttons.length>=10)
  for(const b of buttons){
    assert.ok(b.x>=0&&b.y>=0&&b.right<=size.width+.5&&b.bottom<=size.height+.5,JSON.stringify(b))
    assert.ok(b.h>=least&&(b.w>=least||size.width<340),JSON.stringify(b))
  }
  assert.deepEqual(buttons.slice(0,2).map(b=>b.text),['이전으로 돌아가기','나가기'])
  // The picture stays free: the controls cover little of it.
  const share=buttons.reduce((s,b)=>s+b.w*b.h,0)/size.width/size.height
  assert.ok(share<(options.hasTouch?.17:.05),String(share))
  assert.ok(!await page.locator('#heads-up').isVisible())
  await page.waitForTimeout(700)
  await capture('replay')
  const mode=()=>page.evaluate(()=>window.trip.world.mode)
  assert.equal(await mode(),'exterior')
  if(options.hasTouch){
    for(const view of ['side','top','cab','free']){
      await box.locator(`[data-view=${view}]`).tap()
      assert.equal(await mode(),view)
    }
    assert.ok(await box.locator('.flight-pad').isVisible())
    await capture('free')
  }else for(const [key,view] of [['1','side'],['7','top'],['2','cab'],['3','passenger'],['8','drone'],['9','free'],['5','exterior'],['v','side']]){
    await page.keyboard.press(key)
    assert.equal(await mode(),view)
    await page.waitForTimeout(120)
  }
  const took=await page.evaluate(()=>window.took.slice().sort((a,b)=>a-b))
  console.log(name,'render ms: median',took[took.length>>1].toFixed(1),'p95',took[Math.floor(took.length*.95)].toFixed(1),'max',took.at(-1).toFixed(1),'of',took.length)
  if(options.hasTouch)await box.locator('[data-act=skip]').tap()
  else await page.keyboard.press('Enter')
  const report=page.locator('.incident-report')
  await report.waitFor()
  assert.equal(await mode(),'scene')
  await page.waitForFunction(()=>window.trip.world.emergency?.places.length>=3)
  assert.ok(!await box.locator('.incident-corner').count())
  const still=await page.evaluate(()=>window.trip.after)
  await page.waitForTimeout(500)
  assert.ok(await page.evaluate(()=>window.trip.after)>still+.1,'the scene stands still')
  await capture('report')
  await report.locator('[data-act=rewind]').click()
  const back=await page.evaluate(()=>{
    const {sim,world,stage}=window.trip
    return {stage,derailed:!!sim.derailment,position:sim.position,notch:sim.notch,mode:world.mode,wreck:!!world.wreck,
      cars:world.train.cars.every(car=>car.visible)}
  })
  assert.ok(back.position<before)
  assert.deepEqual({...back,position:0},{stage:'on',derailed:false,position:0,notch:0,mode:'cab',wreck:false,cars:true})
  assert.ok(await page.locator('#heads-up').isVisible())
  await page.waitForTimeout(400)
  await capture('back')
  await page.close()
}
try{
  await Promise.all([check('desktop',{viewport:{width:1280,height:760}}),
    check('phone',{...devices['iPhone 14'],defaultBrowserType:undefined}),
    check('phone-wide',{...devices['iPhone 14 landscape'],defaultBrowserType:undefined})])
  assert.deepEqual(errors,[])
  console.log('PASS')
}finally{await browser.close()}
