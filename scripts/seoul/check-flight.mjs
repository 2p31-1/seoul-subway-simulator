// Run against the development server. No debug globals in the shipped game.
import {chromium,devices} from 'playwright'
import {mkdir} from 'node:fs/promises'
import assert from 'node:assert/strict'

const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio','--use-angle=metal','--ignore-gpu-blocklist']})
const root='http://127.0.0.1:'+(process.env.PORT||5287)
const dest=process.env.CAPTURE_DIR||'outputs/seoul/flight'
await mkdir(dest,{recursive:true})
/** 한양대역: 승강장에서 계단으로 대합실에 오르고, 거리로 나갔다가 입구로 다시 들어온다. */
async function visit(page,read,settled,shoot){
  const go=(target,seconds)=>page.evaluate(([target,seconds])=>new Promise(done=>{
    // 화면은 실제 조작과 같은 길로 움직인다: W를 누르고 목표를 본다.
    const w=window.fly.world,{flight}=w,{person}=flight,p=flight.position,end=performance.now()+seconds*1000
    const key=(type,code)=>window.dispatchEvent(new KeyboardEvent(type,{code,key:code.slice(3).toLowerCase(),bubbles:true}))
    key('keydown','KeyW')
    // 기둥에 막히면 한쪽으로 비켜 간다.
    let near=Infinity,since=performance.now(),aside
    const step=()=>{
      const u=p.x,v=p.z,now=performance.now(),far=Math.hypot(u-target.x,v-target.z)
      if(far<near-.1){near=far;since=now}
      else if(!aside&&now-since>1500){aside=now;key('keydown','KeyD')}
      if(aside&&now-aside>700){key('keyup','KeyD');aside=undefined;near=Infinity;since=now}
      if(!flight.unsettled)person.yaw=Math.atan2(u-target.x,v-target.z)
      requestAnimationFrame(()=>{
        const jumped=Math.hypot(p.x-u,p.z-v)>4
        if(!jumped&&Math.hypot(p.x-target.x,p.z-target.z)>.35&&performance.now()<end)return step()
        key('keyup','KeyW');key('keyup','KeyD')
        done(jumped)
      })
    }
    step()
  }),[target,seconds])
  const way=await page.evaluate(()=>{
    const w=window.fly.world,st=w.course.nearest(w.flight.distance),{way}=w.passages.inside(st)
    const [a,b]=way,k=Math.hypot(b.x-a.x,b.z-a.z),u=(b.x-a.x)/k,v=(b.z-a.z)/k,c=w.course.frame(st.d)
    return {before:{x:a.x-u*2,z:a.z-v*2},end:b,
      // 계단 끝에서 옆으로 돌아 선로 위쪽 바닥
      hall:[1,-1].map(s=>({x:b.x+(u-v*3.4*s)*.6,z:b.z+(v+u*3.4*s)*.6})).sort((p,q)=>Math.hypot(p.x-c.x,p.z-c.z)-Math.hypot(q.x-c.x,q.z-c.z))[0],out:{x:b.x+u*40,z:b.z+v*40}}
  })
  await go(way.before,120)
  assert.ok(!await go(way.end,40),'계단 끝에서 대합실을 둘러볼 수 있어야 함')
  await shoot('stairs-top')
  await go(way.hall,15)
  const hall=await shoot('hall')
  assert.ok(hall.grounded&&hall.feet-hall.rail>6,'대합실에 오르기')
  // 막다른 벽에 닿으면 밖으로 이어진다.
  if(!await go(way.end,15)&&!await go(way.out,30))assert.fail('벽에서 나가기 '+await page.evaluate(b=>{
    const {person,position:p}=window.fly.world.flight
    return JSON.stringify([p.x-b.x,person.feet-b.y,p.z-b.z,person.stuck,person.wish])
  },way.end))
  await settled()
  const street=await shoot('street')
  assert.ok(Math.hypot(street.x-hall.x,street.z-hall.z)>8&&!street.roofed,'거리로 나가기')
  const mouth=await page.evaluate(()=>{const e=window.fly.world.passages.last;return e&&{x:e.x,z:e.z}})
  assert.ok(mouth)
  assert.ok(await go(mouth,30),'입구에서 들어가기')
  await settled()
  const again=await shoot('inside')
  assert.ok(Math.hypot(again.x-hall.x,again.z-hall.z)<12&&again.feet-again.rail>1&&again.feet-again.rail<8,'입구로 들어가기')
}
try{
  for(const [route,station,mobile,light] of [
    ['K1','용산',false,'day'],['K7','장암',true,'day'],['K5','여의도',false,'night'],
    ['K2','한양대',false,'day'],['K4','한대앞',false,'day'],['Kc','문산',true,'night']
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
      const {camera,mode,renderer,flight,course}=window.fly.world,{person}=flight
      return {x:camera.position.x,y:camera.position.y,z:camera.position.z,mode,sky:flight.sky,
        feet:person.feet,grounded:person.grounded,flying:person.flying,crouched:person.crouched,wish:{...person.wish},roofed:person.feet>window.fly.world.city.ground(flight.position.x,flight.position.z)+.8,yaw:person.yaw,rail:course.frame(flight.distance).y,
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
    /** 손가락이나 마우스로 단추를 누르고 있는다. */
    const press=async (button,ms,slide)=>{
      const box=await page.locator('#flight '+button).boundingBox()
      assert.ok(box,button)
      await page.mouse.move(box.x+box.width/2,box.y+box.height/2)
      await page.mouse.down()
      if(slide)await page.mouse.move(box.x+box.width/2+slide[0]*box.width,box.y+box.height/2+slide[1]*box.height,{steps:3})
      await wait(ms)
      const state=await read()
      await page.mouse.up()
      return state
    }
    const settled=()=>page.waitForFunction(()=>window.fly.world.person.grounded&&!window.fly.world.flight.unsettled)
    if(mobile){
      await press('[data-flight=up]',650)
      assert.ok((await read()).y>drone.y)
      await page.setViewportSize({width:727,height:393})
      await shoot('wide')
      await pick('free')
    }else{
      await page.mouse.move(612,335)
      await page.mouse.wheel(0,-150)
      await wait(550)
      assert.ok(distance(drone,await read())>.2)
      await page.keyboard.press('r')
      await page.keyboard.press('2')
      await page.keyboard.press('9')
    }
    if(mobile){await page.locator('#flight [data-flight=reset]').tap().catch(()=>page.keyboard.press('r'))}
    await settled()
    // 걷기: 승강장이나 땅에 서고, 앞으로 걷고, 뛰었다가 내려온다.
    const free=await shoot('walk')
    assert.equal(free.mode,'free')
    if(mobile){
      const walked=await press('[data-flight=forward]',700)
      assert.ok(distance(free,walked)>.4,'패드로 걷기')
      // 앞을 누른 채 옆으로 밀면 비스듬히 간다.
      // 옆이 안전문이면 미끄러지므로 자리가 아니라 가려는 방향을 본다.
      const {wish,yaw}=await press('[data-flight=forward]',700,[1.1,0])
      const ahead=-wish.x*Math.sin(yaw)-wish.z*Math.cos(yaw),right=wish.x*Math.cos(yaw)-wish.z*Math.sin(yaw)
      assert.ok(ahead>.5&&right>.5,'비스듬히 걷기 '+ahead.toFixed(2)+' '+right.toFixed(2))
      // 웅크리기 단추는 누를 때마다 바뀐다.
      await press('[data-flight=crouch]',80);await wait(120)
      assert.equal((await read()).crouched,true)
      await press('[data-flight=crouch]',80);await wait(120)
      assert.equal((await read()).crouched,false)
    }else{
      await page.keyboard.down('w');await wait(600);await page.keyboard.up('w')
      assert.ok(distance(free,await read())>.3)
    }
    await settled()
    const jump=async()=>{
      if(mobile)await press('[data-flight=up]',20)
      else await page.keyboard.press('Space',{delay:20})
    }
    // 안전문 옆에서는 문틀에 머리가 걸리므로 처음 자리에서 뛴다.
    await page.keyboard.press('r');await wait(150)
    await settled()
    const floor=(await read()).feet
    // 느린 기계에서도 놓치지 않도록 가장 높은 자리를 화면 안에서 적는다.
    await page.evaluate(()=>{
      const {person}=window.fly.world.flight
      window.peak=person.feet
      const note=()=>{window.peak=Math.max(window.peak,person.feet);if(window.peak<person.feet+9)requestAnimationFrame(note)}
      note()
    })
    await jump()
    await page.waitForFunction(floor=>window.peak>floor+.9,floor,{timeout:20000}).catch(()=>assert.fail('뛰기'))
    await settled()
    assert.equal((await read()).mode,'free')
    // 두 번 빠르게 뛰면 난다. 오르고, 내려와 바닥에 닿으면 다시 걷는다.
    await wait(400)
    // 기계가 바빠 두 번 사이가 벌어지면 그냥 두 번 뛴 것이므로 다시 한다.
    for(let i=0;i<6&&(await read()).mode!=='glide';i++){
      await settled()
      await jump();await jump();await wait(150)
    }
    const flying=await shoot('fly')
    assert.equal(flying.mode,'glide')
    assert.ok(await page.locator('#air-height').isVisible())
    if(mobile){
      const [up,down]=await Promise.all(['up','down'].map(k=>page.locator('#flight [data-flight='+k+']').boundingBox()))
      assert.ok(up.y+up.height<=down.y,'상승과 하강 단추가 겹치지 않음')
    }
    const hovering=await read();await wait(400)
    assert.ok(Math.abs((await read()).feet-hovering.feet)<.3,'떠 있기')
    if(mobile)await press('[data-flight=crouch]',80)
    else await page.keyboard.down('Shift')
    await page.waitForFunction(()=>window.fly.world.mode==='free')
    if(!mobile)await page.keyboard.up('Shift')
    const landed=await read()
    assert.ok(landed.grounded&&!landed.crouched&&Math.abs(landed.feet-floor)<1,'내려서 걷기')
    assert.equal(landed.notch,drone.notch)
    // 느린 화면에서는 두 번 누르기가 한 프레임 안에 끝난다.
    const twice=()=>page.evaluate(()=>{
      for(const type of ['keydown','keyup','keydown','keyup'])document.dispatchEvent(new KeyboardEvent(type,{code:'Space',key:' ',bubbles:true}))
    })
    await wait(400)
    await twice()
    await page.waitForFunction(()=>window.fly.world.mode==='glide',null,{timeout:5000}).catch(()=>assert.fail('한 프레임에 두 번 누르기'))
    await wait(400)
    await twice()
    await page.waitForFunction(()=>window.fly.world.mode==='free',null,{timeout:5000}).catch(()=>assert.fail('두 번 눌러 걷기'))
    await page.keyboard.press('r')
    await settled()
    const reset=await shoot('reset')
    assert.ok(distance(free,reset)<2)
    if(route==='K2')await visit(page,read,settled,shoot)
    await page.keyboard.press('0')
    await wait(200)
    const gliding=await shoot('glide')
    assert.ok(gliding.mode==='glide')
    assert.equal(gliding.notch,drone.notch)
    await page.keyboard.press('2')
    await wait(200)
    assert.equal((await read()).mode,'cab')
    assert.equal(await page.locator('#flight').isVisible(),false)
    assert.deepEqual(errors,[])
    console.log(route,station,drone.sky?'sky':'tunnel','OK')
    await page.close()
  }
}finally{await browser.close()}
