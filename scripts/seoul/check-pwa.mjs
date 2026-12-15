// Run after building and serving the production preview on PORT (default 5297).
// Chromium emulates the mobile browsers. The native install UI is not automated.
import assert from 'node:assert/strict'
import {chromium,devices,errors} from 'playwright'

const path=(process.env.BASE_PATH||'/').replace(/\/?$/,'/')
const base='http://127.0.0.1:'+Number(process.env.PORT||5297)+path
const browser=await chromium.launch({executablePath:process.env.CHROME})
const ios=devices['iPhone 13'],android=devices['Pixel 7']

async function check(label,profile,test){
  const context=await browser.newContext({...profile,locale:'ko-KR'})
  const failures=[]
  context.on('weberror',e=>failures.push(e.error().message))
  context.on('console',m=>{if(m.type()==='error')failures.push(m.location().url+' '+m.text().slice(0,400))})
  context.setDefaultTimeout(30000)
  try{
    await test(context)
    assert.deepEqual(failures,[],label)
    console.log('PASS',label)
  }finally{await context.close()}
}

async function home(context){
  const page=await context.newPage()
  const response=await page.goto(base)
  assert.ok(response.ok(),'home '+response.status())
  await page.locator('#s-map').waitFor()
  assert.ok(await page.locator('#station option').count()>1)
  return {page,response}
}

// Watch for a delayed auto-open as well as a dialog already on screen.
async function noInvite(page){
  await assert.rejects(page.locator('#install-seoul').waitFor({timeout:500}),errors.TimeoutError)
}

try{
  await check('iOS Safari guidance, dismissal and manual reopen',ios,async context=>{
    const {page}=await home(context)
    const invite=page.locator('#install-seoul')
    await invite.waitFor()
    assert.match(await invite.innerText(),/Safari.*공유.*홈 화면에 추가/)
    await page.locator('#install-dismiss').click()
    await invite.waitFor({state:'hidden'})
    await page.reload()
    await page.locator('#s-map').waitFor()
    await noInvite(page)
    await page.locator('#options').click()
    await page.locator('#install-help').click()
    await invite.waitFor()
    await page.locator('#install-dismiss').click()
    await invite.waitFor({state:'hidden'})
  })

  await check('Android deferred install prompt',android,async context=>{
    const {page}=await home(context)
    await page.locator('#install-seoul').waitFor()
    const deferred=await page.evaluate(()=>{
      const event=new Event('beforeinstallprompt',{cancelable:true})
      window.promptCalls=0
      let choose
      event.userChoice=new Promise(resolve=>{choose=resolve})
      event.prompt=()=>{
        window.promptCalls++
        choose({outcome:'accepted',platform:'web'})
        return event.userChoice
      }
      window.dispatchEvent(event)
      return event.defaultPrevented
    })
    assert.equal(deferred,true)
    assert.equal(await page.evaluate(()=>window.promptCalls),0)
    await page.locator('#install-confirm').click()
    assert.equal(await page.evaluate(()=>window.promptCalls),1)
    await page.locator('#install-seoul').waitFor({state:'hidden'})
    await page.evaluate(()=>window.dispatchEvent(new Event('appinstalled')))
    await page.locator('#options').click()
    assert.ok(await page.locator('#install-help').isHidden())
  })

  await check('desktop does not auto-open',{viewport:{width:1440,height:900}},async context=>{
    await noInvite((await home(context)).page)
  })

  for(const [platform,profile] of [['iOS',ios],['Android',android]]){
    await check(platform+' standalone',profile,async context=>{
      await context.addInitScript(platform=>{
        if(platform==='iOS'){
          Object.defineProperty(navigator,'standalone',{value:true})
        }else{
          const match=window.matchMedia.bind(window)
          window.matchMedia=query=>/display-mode:\s*standalone/.test(query)?match('all'):match(query)
        }
      },platform)
      const {page}=await home(context)
      await noInvite(page)
      await page.locator('#options').click()
      assert.ok(await page.locator('#install-help').isHidden())
    })
  }

  await check('manifest, service worker and offline home relaunch',android,async context=>{
    // Cache Storage is origin-wide, including unrelated project sites.
    const otherCache=path==='/'?'seoul-sim:/other/:old':'seoul-sim-older'
    const seed=await context.newPage()
    await seed.route(base+'pwa-test',route=>route.fulfill({contentType:'text/html',body:'<link rel="icon" href="data:,">'}))
    await seed.goto(base+'pwa-test')
    await seed.evaluate(async name=>{await caches.open(name)},otherCache)
    await seed.close()
    const {page}=await home(context)
    const icon=page.locator('#install-seoul img')
    await icon.waitFor()
    assert.equal(await icon.evaluate(img=>img.src),base+'icons/seoul-192.png')
    const href=await page.locator('link[rel=manifest]').getAttribute('href')
    assert.equal(new URL(href,base).href,base+'seoul.webmanifest')
    const manifest=await context.request.get(base+'seoul.webmanifest')
    assert.ok(manifest.ok())
    const app=await manifest.json()
    assert.equal(app.display,'standalone')
    for(const field of ['start_url','scope','id'])assert.equal(app[field],path)
    for(const size of ['192x192','512x512'])assert.ok(app.icons.some(icon=>icon.sizes===size))
    for(const icon of app.icons){
      assert.ok(new URL(icon.src,manifest.url()).href.startsWith(base+'icons/'))
      const size=await page.evaluate(async src=>{
        const image=new Image()
        image.src=src
        await image.decode()
        return image.naturalWidth+'x'+image.naturalHeight
      },new URL(icon.src,manifest.url()).href)
      assert.equal(size,icon.sizes,icon.src)
    }
    await page.locator('#install-dismiss').click()
    await page.waitForFunction(()=>navigator.serviceWorker.getRegistration().then(r=>r?.active?.state==='activated'))
    await page.reload()
    await page.locator('#s-map').waitFor()
    await page.waitForLoadState('networkidle')
    assert.equal(await page.evaluate(()=>navigator.serviceWorker.controller.scriptURL),base+'seoul-sw.js')
    assert.equal(await page.evaluate(async()=>(await navigator.serviceWorker.ready).scope),base)
    assert.ok(await page.evaluate(name=>caches.has(name),otherCache))
    await page.close()
    await context.setOffline(true)
    const offline=await home(context)
    assert.ok(offline.response.fromServiceWorker(),'offline document served by worker')
    const distance=await offline.page.evaluate(async()=>{
      const response=await fetch('./wasm/rail_core.wasm')
      const {instance}=await WebAssembly.instantiateStreaming(response)
      return instance.exports.travel(10,12,2)
    })
    assert.equal(distance,22,'cached WASM integrates displacement offline')
    const campus=await offline.page.evaluate(async()=>{
      const ways=await (await fetch('./data/seoul-campus.json')).json()
      return ['steps','footway','service'].every(kind=>ways.some(w=>w[1]===kind))
    })
    assert.ok(campus,'campus paths and access roads are available offline')
    await noInvite(offline.page)
  })
}finally{await browser.close()}
