// Run against npm run dev with node tests/saloon-camera.browser.mjs.
// CAPTURE_DIR also saves the rendered views for comparison against car photos.
import assert from 'node:assert/strict'
import {existsSync,mkdirSync,writeFileSync} from 'node:fs'
import {chromium} from 'playwright'

const capture=process.env.CAPTURE_DIR
if(capture)mkdirSync(capture,{recursive:true})
const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader','--mute-audio']
})
try{
  const cases=[['Kn','보라매',2],['Ko','서울역',3],['Kb','인천시청',3],
    ['K1','용산',4],['Kj','회룡',3],['Kp','인천공항1터미널',2]]
  for(const [route,station,doors] of cases){
    const page=await browser.newPage({viewport:{width:1280,height:720}})
    page.setDefaultTimeout(90000)
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    // Keep Vite's hot reload from changing models mid-test.
    await page.routeWebSocket(/.*/,()=>{})
    const record=async name=>{
      if(!capture)return
      const jpeg=await page.evaluate(()=>{
        const world=window.ride.world
        world.render()
        return world.renderer.domElement.toDataURL('image/jpeg',.94)
      })
      writeFileSync(capture+'/'+route+'-'+name+'.jpg',Buffer.from(jpeg.split(',')[1],'base64'))
    }
    await page.addInitScript(()=>localStorage.setItem('ts:prefs:v1',JSON.stringify({
      light:'night',time:'23:30',quality:'high',passengers:true,weather:'clear',muted:true
    })))
    await page.route(/\/src\/game\.ts(\?|$)/,async route=>{
      const response=await route.fetch()
      await route.fulfill({response,body:(await response.text()).replace('begin() {','begin() {window.ride=this;')})
    })
    await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+'/?'+new URLSearchParams({route,station,dir:'1'}))
    await page.click('#drive')
    await page.waitForFunction(()=>window.ride?.stage==='on')
    await page.keyboard.press('2')
    await page.click('#sit')
    await page.waitForFunction(()=>window.ride.world.sitting)
    await page.keyboard.press('h')
    const result=await page.evaluate(()=>{
      const game=window.ride,w=game.world,t=w.train
      game.stage='pause'
      w.render()
      const eye=w.camera.position.clone()
      t.cars[w.listenerCar].worldToLocal(eye)
      return {mode:w.mode,day:w.day,eye:eye.toArray(),z:w.eyeDistance,
        doors:t.doors,psd:game.sim.course.line.train.doors,width:t.width,floor:t.floor}
    })
    assert.equal(result.mode,'passenger')
    assert.equal(result.day,'night')
    assert.equal(result.doors.length,doors)
    assert.deepEqual(result.doors,result.psd)
    assert.ok(Number.isFinite(result.z)&&result.eye.every(Number.isFinite))
    assert.ok(Math.abs(result.eye[1]-result.floor-1.13)<.005)
    assert.ok(Math.abs(Math.abs(result.eye[0])-result.width/2+.432)<.005)
    assert.ok(result.doors.every(z=>Math.abs(z-result.eye[2])>1))
    if(route==='Kn'||route==='K1')assert.ok(Math.abs(result.eye[2])>.22,'seat instead of centre divider')
    await record('seated')
    if(route==='Kj'||route==='Kp'){
      for(const car of [0,1]){
        const [x,,z]=await page.evaluate(i=>{
          const w=window.ride.world
          w.passengerChoice(i,true)
          w.render()
          return w.train.cars[i].worldToLocal(w.camera.position.clone()).toArray()
        },car)
        if(route==='Kj')assert.ok(x*z>0,'seat instead of standing ledge')
        else assert.ok(car===0?x<0:x>0,'long seat instead of transverse backrest')
        await record('seated-'+car)
      }
    }
    // Inspect actual opening alignment from the second passenger car facing
    // the platform. This also exercises the opposite model orientation on Kb.
    if(doors===3){
      let closed
      for(const phase of [0,.17,.55,1]){
        const state=await page.evaluate(async fraction=>{
          const {world:w,sim}=window.ride
          sim.doors=fraction
          w.passengerChoice(1,false)
          w.rot.x=-sim.course.doorSide(sim.current)*Math.PI/2
          w.rot.y=-.14
          w.offset=-w.train.passenger.z
          for(let i=0;i<3;i++){w.render();await new Promise(requestAnimationFrame)}
          // Read only the centre of the door. Merely checking the slider's
          // value misses an inverted camera or a leaf on the opposite wall.
          const sample=document.createElement('canvas')
          sample.width=80;sample.height=72
          const ctx=sample.getContext('2d'),source=w.renderer.domElement
          w.render()
          ctx.drawImage(source,source.width*.3,source.height*.2,source.width*.4,source.height*.6,0,0,80,72)
          const pixels=Array.from(ctx.getImageData(0,0,80,72).data)
          return {open:sim.left+sim.right,eye:w.camera.position.toArray(),pixels}
        },phase)
        assert.equal(state.open,phase)
        assert.ok(state.eye.every(Number.isFinite))
        if(!phase)closed=state.pixels
        if(phase===1){
          const delta=state.pixels.reduce((sum,v,i)=>sum+Math.abs(v-closed[i]),0)/state.pixels.length
          assert.ok(delta>8,route+' doorway failed to visibly open ('+delta+')')
        }
        await record('phase-'+phase)
      }
    }
    assert.deepEqual(errors,[])
    console.log(route+' '+station+' '+doors+' doors, night seat and platform alignment OK')
    await page.close()
  }
}finally{await browser.close()}
