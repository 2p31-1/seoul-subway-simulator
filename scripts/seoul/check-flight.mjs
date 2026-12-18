// Run against the development server. No debug globals in the shipped game.
import {chromium,devices} from 'playwright'
import {mkdir} from 'node:fs/promises'
import assert from 'node:assert/strict'

const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio']})
const root='http://127.0.0.1:'+(process.env.PORT||5287)
const dest=process.env.CAPTURE_DIR||'outputs/seoul/flight'
await mkdir(dest,{recursive:true})
try{
  for(const [route,station,mobile,light] of [
    ['K1','용산',false,'day'],['K7','장암',true,'day'],['K5','여의도',false,'night'],
    ['K4','한대앞',false,'day'],['Kc','문산',true,'night']
  ]){
    if(process.argv.length>2&&!process.argv.slice(2).includes(route))continue
    const page=await browser.newPage(mobile?{...devices['Pixel 5'],deviceScaleFactor:1}:{viewport:{width:1360,height:800}})
    page.setDefaultTimeout(75000)
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    await page.routeWebSocket(/.*/,()=>{})
    await page.route(/\/src\/game\.ts/,async r=>{
      const response=await r.fetch()
      await r.fulfill({response,body:(await response.text()).replace('begin() {','begin() {window.fly=this;')})
    })
    await page.addInitScript(light=>localStorage.setItem('ts:prefs:v1',JSON.stringify({muted:true,light,quality:'high'})),light)
    const wait=ms=>page.waitForTimeout(ms)
    const read=()=>page.evaluate(()=>{
      const {camera,mode,renderer,flight}=window.fly.world
      return {x:camera.position.x,y:camera.position.y,z:camera.position.z,mode,sky:flight.sky,
        notch:window.fly.sim.notch,stage:window.fly.stage,draws:renderer.info.render.calls}
    })
    const shoot=async id=>{
      await wait(500)
      await page.screenshot({path:dest+'/'+route+'-'+id+'.jpg',quality:91})
      const state=await read()
      assert.equal(state.stage,'on')
      assert.ok(Number.isFinite(state.x+state.y+state.z)&&state.draws>0)
      return state
    }
    const distance=(p,q)=>Math.hypot(p.x-q.x,p.y-q.y,p.z-q.z)
    await page.goto(root+'/?'+new URLSearchParams({route,station,dir:'1'}))
    if(mobile)await page.locator('#install-dismiss').tap()
    await page.click('#drive')
    await page.waitForFunction(()=>window.fly?.stage==='on')
    const pick=async view=>{
      const toggle=page.locator('[data-sheet=views]')
      if(await toggle.getAttribute('aria-expanded')!=='true')await toggle.tap()
      await page.locator('[data-view='+view+']').tap()
      // 시점을 고른 뒤 잠시 열려 있는 서랍이 비행 단추를 덮는다.
      await page.locator('#sheet-views').waitFor({state:'hidden'})
    }
    if(mobile)await pick('drone')
    else await page.keyboard.press('8')
    const drone=await shoot('drone')
    assert.equal(drone.mode,'drone')
    if(mobile){
      const button=page.locator('[data-flight=up]')
      const box=await button.boundingBox()
      assert.ok(box)
      await page.mouse.move(box.x+box.width/2,box.y+box.height/2)
      await page.mouse.down()
      await wait(650)
      await page.mouse.up()
      assert.ok((await read()).y>drone.y)
      await page.setViewportSize({width:727,height:393})
      await shoot('wide')
      await pick('free')
    }else{
      await page.mouse.move(612,335)
      await page.mouse.wheel(0,-150)
      await wait(550)
      assert.ok(distance(drone,await read())>.2)
      await page.keyboard.press('9')
    }
    const free=await shoot('free')
    assert.equal(free.mode,'free')
    for(const key of ['w','q']){
      await page.keyboard.down(key)
      await wait(600)
      await page.keyboard.up(key)
    }
    const moved=await shoot('moved')
    assert.equal(moved.notch,drone.notch)
    assert.ok(distance(free,moved)>.3)
    await page.keyboard.press('r')
    const reset=await shoot('reset')
    assert.ok(distance(moved,reset)>.3)
    await page.keyboard.press('v')
    await page.waitForSelector('#air-height')
    const gliding=await shoot('glide')
    assert.ok(gliding.mode==='glide'&&gliding.sky)
    assert.equal(gliding.notch,drone.notch)
    await page.keyboard.down('Shift')
    await wait(500)
    await page.keyboard.up('Shift')
    assert.ok(distance(gliding,await read())>1)
    await page.keyboard.press('v')
    await wait(200)
    assert.equal((await read()).mode,'cab')
    assert.equal(await page.locator('#flight').isVisible(),false)
    assert.deepEqual(errors,[])
    console.log(route,station,drone.sky?'sky':'tunnel','OK')
    await page.close()
  }
}finally{await browser.close()}
