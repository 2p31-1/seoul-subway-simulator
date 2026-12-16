import {chromium} from 'playwright'
import assert from 'node:assert/strict'
import {mkdir} from 'node:fs/promises'

// Fixed map-space viewpoints for checking the sloping campus and the
// north portal independently of the train's position on the loop.
const dir=process.env.CAPTURE_DIR||'outputs/seoul/campus'
const light=process.argv[2]||'day'
const direction=Number(process.argv[3]||-1)
assert.ok(direction===1||direction===-1)
await mkdir(dir,{recursive:true})
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio']})
try{
  const page=await browser.newPage({viewport:{width:1280,height:760}})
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
  await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+'/?route=K2&station=한양대&dir='+direction)
  await page.click('#drive')
  await page.waitForFunction(()=>window.fly?.stage==='on')
  assert.equal(await page.evaluate(()=>window.fly.world.course.dir),direction)
  await page.keyboard.press('6')
  await page.waitForFunction(()=>window.fly.world.mode==='front')
  await page.waitForTimeout(600)
  await page.screenshot({path:`${dir}/hanyang-front-${light}-${direction}.jpg`,quality:92})
  await page.keyboard.press('9')
  await page.waitForFunction(()=>window.fly.world.mode==='free')
  // The normal free camera stays above the terrain. Hold its pose for
  // interior inspections below the campus, without changing the game.
  await page.evaluate(()=>{window.fly.world.flight.update=()=>{}})
  await page.addStyleTag({content:'body *:not(canvas):not(:has(canvas)){visibility:hidden!important}'})
  for(const [id,...pos] of [
    ['portal',5792,25,1041,.106,.015],
    ['west',5783,25,1130,-2.6,-.04],
    ['windows',5803,25,1170,2.36,0],
    ['wall',5814,25,1170,-2.36,0],
    ['east',5860,65,1170,1.1,-.58],
    ['south',5824,31,1288,.13,-.12],
    ['cut',5756,60,1054,-.68,-.61],
    ['road',5720,66,1120,-.79,-.38],
    ['campus',5850,185,1270,-.75,-.60],
    ['stairs',5814,36,1120,-2,-.56]
  ]){
    await page.evaluate(([x,y,z,yaw,pitch])=>{
      const {flight}=window.fly.world
      flight.position.set(x,y,z)
      Object.assign(flight,{yaw,pitch})
    },pos)
    await page.waitForFunction(([x,y,z])=>{
      const {camera,renderer}=window.fly.world
      const p=camera.position
      return Math.hypot(p.x-x,p.y-y,p.z-z)<.1&&renderer.info.render.calls>0
    },pos)
    await page.waitForTimeout(600)
    await page.screenshot({path:`${dir}/hanyang-${id}-${light}-${direction}.jpg`,quality:92})
    console.log(id,light,await page.evaluate(()=>window.fly.world.renderer.info.render.calls),'draws')
  }
  assert.deepEqual(errors,[])
}finally{await browser.close()}
