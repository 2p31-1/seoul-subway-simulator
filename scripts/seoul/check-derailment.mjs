// Drive from a standstill using the public controls. Read state through the
// Vite response in the test tab only. No speed, risk or obstacle injection.
import {chromium} from 'playwright'
import {mkdir} from 'node:fs/promises'
import assert from 'node:assert/strict'

const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
const dest=process.env.CAPTURE_DIR||'outputs/seoul/derailment'
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
await mkdir(dest,{recursive:true})
try{
  for(const [route,station,cause,light,dir=1] of [
    ['K7','장암','overspeed','day'],['KjD','탑석','buffer','night'],['K1','청산','brake','day'],
    ['K7','도봉산','ATC','day',-1],['Kd','신포','ATS','night'],['K1','동인천','ATS','day']
  ]){
    const errors=[]
    const page=await browser.newPage({viewport:{width:1280,height:760},locale:'ko-KR'})
    const capture=frame=>page.screenshot({path:dest+'/'+cause+'-'+frame+'.jpg',quality:93})
    try{
      page.setDefaultTimeout(90000)
      page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
      page.on('pageerror',err=>errors.push(err.message))
      await page.routeWebSocket(/.*/,()=>{})
      await page.addInitScript(light=>localStorage.setItem('ts:prefs:v1',JSON.stringify({
        light,weather:'clear',quality:'high',muted:true,assist:false
      })),light)
      await page.route(/\/src\/game\.ts/,async route=>{
        const response=await route.fetch()
        const body=(await response.text()).replace('begin() {','begin() {window.trip=this;')
        await route.fulfill({response,body})
      })
      await page.goto(base+'/?'+new URLSearchParams({route,station,dir}))
      await page.click('#drive')
      await page.waitForFunction(()=>window.trip?.stage==='on')
      const press=key=>page.keyboard.press(key)
      await press('Space')
      await page.waitForFunction(()=>window.trip.sim.phase==='closed')
      for(let i=0;i<5;i++)await press('z')
      await press('t')
      await press('t')
      if(cause==='ATS'||cause==='ATC'){
        await page.waitForFunction(()=>window.trip.sim.terminalSignal?.braking)
        assert.equal(await page.evaluate(()=>window.trip.sim.terminalSignal.system),cause)
        await capture(route+'-protect')
        await page.waitForFunction(()=>window.trip.sim.phase==='stopped')
        assert.deepEqual(await page.evaluate(()=>{
          const s=window.trip.sim
          return [s.terminalSignal.limit,s.velocity,s.current===s.final,s.derailment?.cause??null]
        }),[0,0,true,null])
        assert.equal(await page.locator('#limit').innerText(),'0')
        await capture(route+'-safe')
        assert.deepEqual(errors,[])
        console.log('PASS',route,station,cause,'automatic terminal stop')
        continue
      }
      if(cause!=='buffer'){
        await page.waitForFunction(()=>window.trip.sim.derailRisk>.08)
        if(cause==='brake')await press('/')
        await capture('warning')
      }
      if(cause==='brake'){
        await page.waitForFunction(()=>window.trip.sim.speed===0)
        assert.equal(await page.evaluate(()=>window.trip.sim.derailment),undefined)
        await capture('safe')
      }else{
        await page.waitForFunction(()=>window.trip.sim.derailment?.elapsed>1.6)
        assert.deepEqual(await page.evaluate(()=>[window.trip.sim.derailment.cause,window.trip.rate]),[cause,1])
        await capture('slide')
        await page.waitForSelector('.incident-report')
        await capture('end')
        assert.equal(await page.locator('[data-act=turn]').count(),0)
      }
      assert.deepEqual(errors,[])
      console.log('PASS',route,station,cause,await page.evaluate(()=>window.trip.sim.derailment??window.trip.sim.velocity))
    }finally{await page.close()}
  }
}finally{await browser.close()}
