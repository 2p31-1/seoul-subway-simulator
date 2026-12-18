// With npm run dev running, use node tests/changeover-hud.browser.mjs.
import assert from 'node:assert/strict'
import {existsSync} from 'node:fs'
import {chromium,devices} from 'playwright'

const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader','--mute-audio']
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
    await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+'/?route='+line+'&station='+station)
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
        for(const el of document.querySelectorAll('#branch-choice,.trip-context,.console,.speedo,.views-and-action,.game-buttons,#state-pill,#in-car:not([hidden]),.speedo #changeover,.touch-cab #driver,.touch-cab .cues>*,.touch-cab .thumb-row,.touch-cab .game-top .ghost,.touch-cab #flight')){
          const r=el.getBoundingClientRect()
          if(!r.width||!r.height)continue
          const name=el.id||el.className
          for(const [other,b] of rects)if(r.left<b.right&&r.right>b.left&&r.top<b.bottom&&r.bottom>b.top)issues.push(name+' overlaps '+other)
          rects.push([name,r])
        }
        if(document.querySelector('.touch-cab')){
          for(const button of document.querySelectorAll('#driver button,.ghost,.context button,.views button,#changeover button,#brake-blend button,#in-car button')){
            if(!button.offsetWidth)continue
            const {x,y,width,height}=button.getBoundingClientRect()
            // Short pills extend their target with a pseudo-element. Disabled
            // controller zones pass a drag through to the lever itself.
            const target=height+(button.closest('.context')?2*-parseFloat(getComputedStyle(button,':before').top):0)
            const hit=document.elementFromPoint(x+width/2,y+height/2)
            if(width<44||target<44||!(button.contains(hit)||button.disabled&&button.parentElement.contains(hit)))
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
  // Switches sit in the cab sheet until the train needs them.
  const sheet=async name=>{
    const toggle=page.locator('[data-sheet='+name+']')
    if(await toggle.getAttribute('aria-expanded')!=='true')await toggle.tap()
  }
  let finger,fingerPage
  const touch=async(type,x,y)=>{
    if(fingerPage!==page){fingerPage=page;finger=await page.context().newCDPSession(page)}
    await finger.send('Input.dispatchTouchEvent',{type,touchPoints:type==='touchEnd'?[]:[{x,y}]})
  }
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
  await page.keyboard.press('s')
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
  await page.keyboard.press('w')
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
  assert.match(await page.textContent('#hint'),/ATS 전환/)
  assert.ok(await page.isDisabled('[data-act=power]'))
  await signal.tap()
  assert.equal(await page.textContent('#signal-system'),'ATS')
  assert.ok(await page.isHidden('#change-alert'))
  assert.ok(await page.isEnabled('[data-act=power]'))
  assert.match(await page.textContent('#hint'),/가속해 출발/)
  await open('K2','성수')
  assert.ok(await page.isHidden('#changeover'))
  await page.keyboard.press('Space')
  await page.evaluate(()=>{window.trip.sim.step(4.5);window.trip.hud.update(1)})
  await page.keyboard.press('f')
  await sheet('cab')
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
        await sheet('views')
        await page.tap('[data-view='+view+']')
        assert.equal(await page.evaluate(()=>window.trip.world.mode),view)
        if(view==='window'){
          await page.tap('#view',{position:{x:width/2,y:height*.3}})
          await checkLayout([[width,height]])
        }
      }
      await sheet('views')
      await page.tap('#desk-view')
      assert.equal(await page.getAttribute('#desk-view','aria-pressed'),'true')
      await page.tap('[data-view=cab]')
      await page.tap('#view',{position:{x:width/2,y:height*.45}})
      assert.equal(await page.locator('.sheet:visible').count(),0)
      // The door and ATO come to the thumb without opening a sheet.
      await page.tap('.context #door')
      await page.evaluate(()=>{window.trip.sim.step(4.5);window.trip.hud.update(1)})
      await page.tap('.context #ato')
      assert.ok(await page.evaluate(()=>window.trip.sim.ato))
      await sheet('cab')
      await page.tap('[data-act=regen]')
      assert.ok(await page.evaluate(()=>window.trip.sim.brakes.cutOut))
      await page.tap('[data-act=regen]')
      await page.tap('#ato')
      const notch=()=>page.evaluate(()=>window.trip.sim.notch)
      for(const [key,value] of [['power',1],['neutral',0],['brake',-1]]){
        await page.tap('[data-act='+key+']')
        assert.equal(await notch(),value,profile+' '+key)
      }
      // A brush against the emergency button does nothing. Holding it does.
      await page.tap('[data-act=emergency]')
      assert.equal(await notch(),-1)
      const box=await page.locator('#driver').boundingBox()
      const x=box.x+box.width/2,end=box.y+box.height-20
      await touch('touchStart',x,end)
      await page.waitForFunction(()=>window.trip.sim.notch===-9)
      await touch('touchEnd')
      await page.tap('[data-act=neutral]')
      // Drag from the neutral mark. Full service has a detent before emergency.
      const unit=await page.locator('#driver').evaluate(el=>parseFloat(getComputedStyle(el).getPropertyValue('--step')))
      const middle=box.y+17+unit*5
      await touch('touchStart',x,middle)
      const reaches=n=>page.waitForFunction(n=>window.trip.sim.notch===n,n,{timeout:10000})
      await touch('touchMove',x,middle+unit*4)
      await reaches(-4)
      await touch('touchMove',x,middle+unit*9)
      await reaches(-8)
      await page.waitForTimeout(260)
      assert.equal(await notch(),-8)
      await touch('touchMove',x,middle+unit*10+2)
      await reaches(-9)
      await touch('touchMove',x,middle-unit*3)
      await reaches(3)
      await touch('touchEnd')
      assert.equal(await notch(),3)
      await page.tap('[data-act=neutral]')
      assert.equal(await notch(),0)
      // With the doors open a pull through N releases the brake and stops there.
      await page.evaluate(()=>{window.trip.sim.setNotch(-5);window.trip.sim.doors=1;window.trip.hud.update(1)})
      await touch('touchStart',x,middle)
      await touch('touchMove',x,middle-unit*7)
      await reaches(0)
      await touch('touchEnd')
      await page.evaluate(()=>{window.trip.sim.doors=0;window.trip.hud.update(1)})
      // Hold to repeat, then pull without lifting. Repetition stops there.
      await touch('touchStart',x,middle+unit*6)
      await page.waitForFunction(()=>window.trip.sim.notch<=-3)
      await touch('touchMove',x,middle+unit*5)
      await page.waitForFunction(()=>window.trip.hud.touch.grip.moved)
      const held=await page.evaluate(()=>window.trip.hud.touch.grip.base)
      await touch('touchMove',x,middle+unit*3)
      await reaches(held+2)
      await page.waitForTimeout(350)
      assert.equal(await notch(),held+2)
      await touch('touchEnd')
      await page.tap('[data-act=neutral]')
      await sheet('menu')
      await page.tap('#sheet-menu [data-act=pause]')
      await page.tap('[data-act=resume]')
      assert.equal(await page.evaluate(()=>window.trip.stage),'on')
      await page.evaluate(()=>cancelAnimationFrame(window.trip.raf))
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
