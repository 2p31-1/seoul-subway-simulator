// With npm run dev running, use node tests/changeover-hud.browser.mjs.
import assert from 'node:assert/strict'
import {existsSync} from 'node:fs'
import {chromium,devices} from 'playwright'

const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader']
})
try{
  const errors=[]
  async function testPage(options){
    const page=await browser.newPage(options)
    await page.addLocatorHandler(page.locator('#install-seoul[open]'),()=>page.tap('#install-dismiss'))
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    await page.addInitScript(()=>localStorage.setItem('ts:prefs:v1',JSON.stringify({
      time:'12:00',weather:'clear',quality:'low',muted:true
    })))
    // Pause the simulation clock at a reproducible position while keeping
    // the real keyboard, touch handlers and HUD active in the Vite page.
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
    await page.routeWebSocket(/.*/,()=>{})
    return page
  }
  let page=await testPage({viewport:{width:1420,height:810},hasTouch:true})
  async function open(line,station){
    await page.goto('http://127.0.0.1:5287/?route='+line+'&station='+station)
    await page.click('#drive')
    await page.waitForSelector('#loading[hidden]',{state:'attached',timeout:90000})
    assert.ok(await page.evaluate(()=>window.trip?.stage==='on'),errors.join('\n'))
  }
  function move(distance){
    return page.evaluate(offset=>{
      const {sim,hud,host,world}=window.trip
      sim.phase='driving'
      sim.doors=0
      sim.speed=12
      sim.position=offset<0?sim.target.d+offset:sim.current.d+offset
      sim.step(1/60)
      host.branch(sim)
      hud.update(1)
      world.render()
    },distance)
  }
  async function checkLayout(sizes=[[568,320],[844,390],[320,568],[390,844],[750,342],[863,360],[1420,810]]){
    for(const [width,height] of sizes){
      await page.setViewportSize({width,height})
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))))
      const overlaps=await page.evaluate(()=>{
        const issues=[]
        const rects=[]
        for(const el of document.querySelectorAll('#branch-choice,.trip-context,.console,.speedo,.views-and-action,.game-buttons,#state-pill,#in-car:not([hidden]),.speedo #brake-blend,.speedo #changeover')){
          const r=el.getBoundingClientRect()
          const name=el.id||el.className
          for(const [other,b] of rects)if(r.left<b.right&&r.right>b.left&&r.top<b.bottom&&r.bottom>b.top)issues.push(name+' overlaps '+other)
          rects.push([name,r])
        }
        if(document.querySelector('.touch-cab')){
          for(const button of document.querySelectorAll('#driver button,.views button,#changeover button,#brake-blend button')){
            if(!button.offsetWidth)continue
            const {x,y,width,height}=button.getBoundingClientRect()
            if(width<44||height<44||!button.contains(document.elementFromPoint(x+width/2,y+height/2)))
              issues.push([button.dataset.act||button.dataset.view,x,y,width,height])
          }
        }
        return issues
      })
      assert.deepEqual(overlaps,[],width+'×'+height)
    }
  }
  const power=page.locator('[data-act=switch-power]'),signal=page.locator('[data-act=switch-signal]')
  const notice=page.locator('#change-notice')
  const regen=page.locator('[data-act=regen]')
  const step=()=>page.evaluate(()=>{
    window.trip.sim.step(.5)
    window.trip.hud.update(1)
  })
  await open('K1','서울역')
  await checkLayout()
  assert.ok(await power.isDisabled())
  await page.keyboard.press('j')
  assert.equal(await page.textContent('#supply'),'DC')
  await move(500)
  await checkLayout()
  assert.equal(await page.textContent('#regen-state'),'회생 대기')
  await page.keyboard.press('ArrowDown')
  await step()
  assert.equal(await page.textContent('#regen-state'),'회생 작동')
  assert.notEqual(await page.textContent('#regen-level'),'0%')
  await page.keyboard.press('i')
  assert.equal(await page.textContent('#regen-state'),'회생 개방')
  assert.equal(await page.textContent('#regen-action'),'복귀')
  assert.equal(await page.textContent('#regen-level'),'0%')
  assert.notEqual(await page.textContent('#air-level'),'0%')
  await regen.tap()
  await step()
  assert.equal(await page.textContent('#regen-state'),'회생 작동')
  await page.keyboard.press('n')
  await step()
  assert.match(await notice.textContent(),/절연구간 예고.*AC/)
  assert.match(await page.textContent('#change-distance'),/^\d+ m$/)
  assert.ok(await power.isEnabled()&&await signal.isDisabled())
  await page.keyboard.press('j')
  assert.match(await notice.textContent(),/AC 예약/)
  await move(850)
  assert.match(await notice.textContent(),/타행/)
  await page.evaluate(()=>{
    window.trip.sim.speed=0
    window.trip.sim.step(1/60)
    window.trip.hud.update(1)
  })
  assert.match(await notice.textContent(),/구원/)
  await page.keyboard.press('ArrowUp')
  await page.evaluate(()=>{
    window.trip.sim.step(1/60)
    window.trip.hud.update(1)
  })
  assert.match(await notice.textContent(),/구원 이동/)
  await move(910)
  assert.ok(await page.isHidden('#change-alert'))
  assert.equal(await page.textContent('#supply'),'AC')

  await open('K4','범계')
  await move(-200)
  assert.match(await notice.textContent(),/신호.*ATS/)
  assert.ok(await signal.isEnabled()&&await power.isDisabled())
  await page.keyboard.press('c')
  assert.ok(await signal.isDisabled())
  assert.ok(await regen.isHidden())
  await page.keyboard.press('i')
  assert.equal(await page.evaluate(()=>window.trip.sim.brakes.cutOut),false)
  await page.keyboard.press('k')
  assert.equal(await page.textContent('#signal-system'),'ATC')
  await page.keyboard.press('c')
  await page.setViewportSize({width:390,height:844})
  await page.evaluate(()=>{
    const {sim,hud}=window.trip
    sim.speed=0
    sim.position=sim.target.d
    sim.step(1/60)
    sim.phase='closed'
    hud.update(1)
  })
  assert.equal(await page.textContent('#change-distance'),'역행 차단')
  assert.match(await page.textContent('#hint'),/ATS.*K/)
  assert.ok(await page.isDisabled('[data-act=power]'))
  await signal.tap()
  assert.equal(await page.textContent('#signal-system'),'ATS')
  assert.ok(await page.isHidden('#change-alert'))
  assert.ok(await page.isEnabled('[data-act=power]'))
  assert.match(await page.textContent('#hint'),/↑/)
  await open('K2','성수')
  assert.ok(await page.isHidden('#changeover'))
  await page.keyboard.press('Space')
  await page.evaluate(()=>{window.trip.sim.step(4);window.trip.hud.update(1)})
  await page.keyboard.press('f')
  await regen.tap()
  assert.ok(await page.evaluate(()=>window.trip.sim.ato&&window.trip.sim.brakes.cutOut))
  await page.keyboard.press('i')
  assert.ok(await page.evaluate(()=>window.trip.sim.ato&&!window.trip.sim.brakes.cutOut))
  // Use Chrome's Playwright phone profiles and rotate each in the same trip.
  for(const name of ['iPhone 13','Pixel 7']){
    await page.close()
    page=await testPage(devices[name])
    await open('K2','성수')
    for(const profile of [name,name+' landscape']){
      const {width,height}=devices[profile].viewport
      await checkLayout([[width,height]])
      assert.ok(await page.isVisible('#game.touch-cab'))
      for(const view of ['exterior','window','cab']){
        await page.tap('[data-view='+view+']')
        assert.equal(await page.evaluate(()=>window.trip.world.mode),view)
        if(view==='window')await checkLayout([[width,height]])
      }
      await page.tap('#desk-view')
      assert.equal(await page.getAttribute('#desk-view','aria-pressed'),'true')
      await page.tap('[data-view=cab]')
      await page.tap('#door')
      await page.evaluate(()=>{window.trip.sim.step(4);window.trip.hud.update(1)})
      await page.tap('#ato')
      assert.ok(await page.evaluate(()=>window.trip.sim.ato))
      await page.tap('[data-act=regen]')
      assert.ok(await page.evaluate(()=>window.trip.sim.brakes.cutOut))
      await page.tap('[data-act=regen]')
      await page.tap('#ato')
      for(const [key,notch] of [['power',1],['neutral',0],['brake',-1],['emergency',-9],['neutral',0]]){
        await page.tap('[data-act='+key+']')
        assert.equal(await page.evaluate(()=>window.trip.sim.notch),notch,profile+' '+key)
      }
      if(profile===name)await open('K2','성수')
    }
    await open('K1','서울역')
    await move(500)
    await page.tap('[data-act=switch-power]')
    assert.equal(await page.textContent('#supply'),'AC')
    await open('K4','범계')
    await move(-200)
    await page.tap('[data-act=switch-signal]')
    assert.equal(await page.textContent('#signal-system'),'ATS')
  }
  assert.deepEqual(errors,[])
  console.log('Keyboard and touch HUD passed, including iPhone 13 and Pixel 7 profiles in both orientations.')
}finally{
  await browser.close()
}
