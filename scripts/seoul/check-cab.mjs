// Run against a development server. Game internals are exposed only in this test.
import {chromium} from 'playwright'
import {mkdir} from 'node:fs/promises'
import assert from 'node:assert/strict'

const dest=process.env.CAPTURE_DIR||'outputs/seoul/cab'
await mkdir(dest,{recursive:true})
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio']})
const base='http://127.0.0.1:'+(process.env.PORT||5287)
try{
  for(const vehicle of ['312025','311047']){
    const twin=vehicle==='311047'
    const page=await browser.newPage({viewport:{width:1430,height:826},locale:'ko-KR'})
    const errors=[]
    page.setDefaultTimeout(80000)
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    page.on('pageerror',e=>errors.push(e.message))
    await page.routeWebSocket(/.*/,()=>{})
    await page.route(/\/src\/game\.ts/,async route=>{
      const response=await route.fetch()
      await route.fulfill({response,body:(await response.text()).replace('begin() {','begin() {window.cabTest=this;')})
    })
    await page.addInitScript(()=>localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'night',quality:'low',muted:true})))
    await page.goto(base+'/?route=K1&station=용산&vehicle='+vehicle)
    await page.click('#drive')
    await page.waitForFunction(()=>window.cabTest?.stage==='on')
    const key=name=>page.keyboard.press(name)
    const hold=async(code,until)=>{
      await page.keyboard.down(code)
      try{await page.waitForFunction(until,undefined,{timeout:6500})}
      finally{await page.keyboard.up(code)}
    }
    const shot=name=>page.screenshot({path:dest+'/'+vehicle+'-'+name+'.jpg'})
    const state=()=>page.evaluate(()=>{
      const {world:w,sim:s,stage}=window.cabTest
      return {yaw:w.rot.x,pitch:w.rot.y,offset:w.offset,fov:w.camera.fov,dir:s.reverser,
        notch:s.notch,head:s.headlight,fog:s.foglight,lamp:w.lamp.intensity,fill:w.fill.intensity,stage}
    })
    const notch=async n=>assert.equal((await state()).notch,n)
    assert.equal(await page.getAttribute('#game','data-dynamics'),'wasm')
    assert.equal(await page.textContent('#handle-layout'),twin?'투핸들':'원핸들')
    await key('F3')
    await page.waitForFunction(()=>/^\d+ FPS$/.test(document.querySelector('#fps').textContent))
    assert.ok(await page.isVisible('#fps'))
    await shot('forward')
    await key('F3')
    assert.ok(await page.isHidden('#fps'))
    await key('u')
    await page.waitForFunction(()=>window.cabTest.world.lamp.intensity===0)
    assert.equal((await state()).fill,0)
    await key('o')
    await page.waitForFunction(()=>window.cabTest.world.fill.intensity>0)
    await shot('fog')
    await page.locator('[data-act=headlight]').click()
    await page.locator('[data-act=foglight]').click()
    assert.equal((await state()).head,true)
    assert.equal((await state()).fog,false)
    await key('ArrowDown')
    assert.equal((await state()).dir,0)
    await key('ArrowDown')
    assert.equal((await state()).dir,-1)
    await key('ArrowUp')
    await key('ArrowUp')
    assert.equal((await state()).dir,1)
    await hold('ArrowLeft',()=>window.cabTest.world.rot.x>.45)
    await key('Shift+ArrowDown')
    assert.ok((await state()).pitch<0)
    await key('r')
    await hold('PageUp',()=>window.cabTest.world.offset<-.2)
    await hold('PageDown',()=>window.cabTest.world.offset>.08)
    await page.mouse.move(650,350)
    await page.mouse.wheel(0,2200)
    await page.waitForFunction(()=>window.cabTest.world.camera.fov>=110)
    await shot('wide')
    await key('r')
    await page.waitForFunction(()=>window.cabTest.world.camera.fov===68)
    assert.equal((await state()).offset,0)
    await page.mouse.down()
    await page.mouse.move(750,350,{steps:5})
    await page.mouse.up()
    const drag=(await state()).yaw
    assert.ok(drag>.13&&drag<.19,'100px drag '+drag)
    await key('r')
    await notch(0)
    for(const [code,dir] of [[']',-1],['\\',0],['[',1]]){
      await key(code)
      assert.equal((await state()).dir,dir)
    }
    await key('x')
    assert.ok(await page.evaluate(()=>window.cabTest.sim.autoDoors))
    await key('s')
    await notch(-1)
    // A held brake does not lock the reverser of a stopped train.
    for(const [code,dir] of [[']',-1],['[',1]]){
      await key(code)
      assert.equal((await state()).dir,dir)
    }
    await page.waitForFunction(()=>window.cabTest.sim.phase==='closing')
    await notch(-1)
    await key('n')
    await page.waitForFunction(()=>window.cabTest.sim.buzzer>0)
    await page.keyboard.down('w')
    await page.waitForFunction(()=>window.cabTest.sim.tractionReady)
    await page.waitForTimeout(400)
    await page.keyboard.up('w')
    await notch(0)
    await hold('z',()=>window.cabTest.sim.notch===5)
    await key('a')
    await notch(4)
    await hold('a',()=>window.cabTest.sim.notch===0)
    await notch(0)
    await key('q')
    await notch(twin?0:-1)
    await key('n')
    await hold('.',()=>window.cabTest.sim.notch===-8)
    await key('z')
    await notch(twin?-8:-7)
    await hold(',',()=>window.cabTest.sim.notch===0)
    await key('n')
    await page.keyboard.down('w')
    await page.evaluate(()=>window.dispatchEvent(new Event('blur')))
    const stopped=(await state()).notch
    await page.waitForTimeout(500)
    await notch(stopped)
    await page.keyboard.up('w')
    await key('n')
    await hold('s',()=>window.cabTest.sim.notch===-8)
    await key('/')
    await notch(-9)
    await shot('brake')
    const stop=await page.evaluate(()=>{
      const {sim:s}=window.cabTest
      s.position=s.target.d-.53
      s.speed=.15
      s.step(.5)
      return s.position
    })
    await page.waitForFunction(()=>window.cabTest.sim.phase==='open')
    await notch(-9)
    await shot('auto-door')
    await page.waitForFunction(()=>window.cabTest.sim.phase==='closed'&&!window.cabTest.sim.buzzer)
    await notch(-9)
    assert.equal(await page.evaluate(()=>window.cabTest.sim.position),stop)
    await key('Space')
    assert.equal(await page.evaluate(()=>window.cabTest.sim.autoDoors),false)
    await notch(-9)
    assert.deepEqual(errors,[])
    console.log(vehicle,'WASM, controller, hold, direction, automatic doors, buzzer, manual brake retention, lights, FPS, view OK')
    await page.close()
  }
}finally{await browser.close()}
