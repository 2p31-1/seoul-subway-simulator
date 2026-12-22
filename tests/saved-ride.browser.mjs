// Run against npm run dev with node tests/saved-ride.browser.mjs [phone|wide|tablet|desk].
// The browser is killed or the tab closed in the middle of a trip, which then goes on. Also captions along with a voice.
import assert from 'node:assert/strict'
import {existsSync,mkdtempSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {chromium} from 'playwright'

const touch={hasTouch:true,isMobile:true}
const sizes={phone:[393,852,touch],wide:[852,393,touch],tablet:[834,1194,touch],desk:[1440,900,{}]}
// How the trip is left, what is done before, and what ends: the browser, only its page, or the tab.
const moments=[
  ['drive',async page=>{await page.waitForFunction(()=>trip.sim.phase==='driving'&&trip.sim.speed>8,null,{timeout:180000})},'browser'],
  ['doors',async()=>{},'page'],
  ['pause',async page=>{await page.evaluate(()=>trip.togglePause())},'tab'],
  ['glide',async page=>{await page.evaluate(()=>trip.view('glide'));await page.waitForTimeout(1500)},'tab']
]
const errors=[]
const url='http://127.0.0.1:'+(process.env.PORT||5287)+'/?route=K3&station=옥수'
async function check(name){
  const [width,height,more]=sizes[name],folder=mkdtempSync(join(tmpdir(),'saved-ride-'))
  const capture=async(page,what)=>{
    if(process.env.CAPTURE)await page.screenshot({path:join(process.env.CAPTURE,'web-'+name+'-'+what+'.jpg'),quality:90,type:'jpeg'})
  }
  let context
  const open=async()=>{
    context=await chromium.launchPersistentContext(folder,{viewport:{width,height},...more,
      ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
      args:['--enable-unsafe-swiftshader','--mute-audio','--remote-debugging-port=0']})
    await context.addInitScript(()=>{
      localStorage.setItem('seoul:install-guide:v1','1')
      if(!localStorage.getItem('ts:prefs:v1'))localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day',quality:'low',volume:.5,captions:true}))
      // Nothing is spoken aloud.
      const synth=Object.assign(new EventTarget(),{getVoices:()=>[{lang:'ko-KR',name:'Yuna',localService:true},{lang:'en-US',name:'Samantha',localService:true}],
        speak:u=>{setTimeout(()=>u.onstart?.(),50)},cancel(){}})
      Object.defineProperty(window,'speechSynthesis',{value:synth})
      window.SpeechSynthesisUtterance=class{constructor(text){this.text=text}}
    })
    await context.routeWebSocket(/.*/,()=>{})
    await context.route(/\/src\/game\.ts(\?|$)/,async route=>{
      const response=await route.fetch()
      await route.fulfill({response,body:await response.text()+`
        const begin=Game.prototype.begin
        Game.prototype.begin=function(){window.trip=this;begin.call(this)}`})
    })
  }
  const start=async()=>{
    const page=await context.newPage()
    page.on('pageerror',e=>errors.push(name+': '+e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(name+': '+m.text())})
    await page.goto(url)
    await page.waitForSelector('#drive')
    return page
  }
  const ready=page=>page.waitForFunction(()=>window.trip&&document.querySelector('#loading').hidden,null,{timeout:120000})
  const kept=page=>page.evaluate(()=>JSON.parse(localStorage.getItem('ts:ride:v1')))
  const now=page=>page.evaluate(()=>{
    const s=trip.sim
    return {stage:trip.stage,view:trip.world.mode,position:s.position,speed:s.speed,notch:s.notch,phase:s.phase,elapsed:s.elapsed,doors:s.doors}
  })
  try{
    await open()
    let page=await start()
    assert.ok(await page.locator('#saved').isHidden())
    await capture(page,'start-empty')
    for(const [what,act,how] of moments){
      // Once is enough for the slow one.
      const end=how==='browser'&&name!=='desk'?'page':how
      await page.click('#ride')
      await ready(page)
      await act(page)
      if(what==='drive'){
        await captions(page)
        // Every five seconds without any sign of the end. But Chrome puts its storage on the disk only about once a
        // minute, which counts when all of it is killed.
        await page.waitForTimeout(end==='browser'?75000:6000)
      }
      const last=await kept(page),left=await now(page)
      if(end==='page'){
        const session=await context.newCDPSession(page)
        void session.send('Page.crash').catch(()=>{})
        await page.waitForEvent('crash')
        await page.close()
      }else if(end==='browser'){
        const session=await context.browser().newBrowserCDPSession()
        const {processInfo}=await session.send('SystemInfo.getProcessInfo')
        const pid=processInfo.find(p=>p.type==='browser')?.id
        assert.ok(pid,'the process of this browser')
        process.kill(pid,'SIGKILL')
        await context.close().catch(()=>{})
        await open()
      }else await page.close({runBeforeUnload:false})
      page=await start()
      const card=page.locator('#saved')
      assert.ok(await card.isVisible(),what)
      const saved=await kept(page)
      assert.ok(left.elapsed-saved.sim.elapsed<(end==='browser'?70:5.5)&&saved.sim.elapsed>=(end==='browser'?1:last.sim.elapsed),what+' '+left.elapsed+' '+saved.sim.elapsed)
      const text=await card.innerText()
      assert.match(text,/계속하기\s+\d\d:\d\d 저장\s+3호선 \S+행 · 옥수/)
      const boxes=await page.evaluate(()=>['#saved','#find','.s-zoom','.s-map a','#ride','#drive'].map(s=>{
        const r=document.querySelector(s).getBoundingClientRect();return [s,r.left,r.top,r.right,r.bottom]}))
      const [,l,t,r,b]=boxes[0]
      assert.ok(l>=0&&t>=0&&r<=width&&b<=height&&b-t>=44)
      for(const [s,x,y,z,w] of boxes.slice(1))assert.ok(l>=z||r<=x||t>=w||b<=y,name+' '+s+' is covered')
      if(what==='drive')await capture(page,'start-saved')
      await page.click('#go-on')
      await ready(page)
      const resumed=await now(page)
      assert.equal(resumed.stage,'pause')
      assert.equal(resumed.view,saved.look.view)
      for(const k of ['position','speed','notch','phase','elapsed','doors'])assert.equal(resumed[k],saved.sim[k],what+' '+k)
      if(what==='drive')await capture(page,'resumed')
      await page.waitForTimeout(500)
      assert.equal((await now(page)).elapsed,resumed.elapsed,'it waits for the player')
      await page.evaluate(()=>trip.togglePause())
      await page.waitForFunction(at=>trip.sim.elapsed>at+.5,resumed.elapsed)
      await page.evaluate(()=>{trip.togglePause();trip.action('exit')})
      assert.equal(await kept(page),null)
      assert.ok(await card.isHidden())
    }
    await page.evaluate(()=>localStorage.setItem('ts:ride:v1','{"version":1,'))
    await page.reload()
    await page.waitForSelector('#drive')
    assert.ok(await page.locator('#saved').isHidden())
    assert.equal(await page.evaluate(()=>localStorage.getItem('ts:ride:v1')),null)
    // The switch in the settings.
    await page.click('#options')
    const label=page.locator('label:has(#env-captions)')
    await label.scrollIntoViewIfNeeded()
    await capture(page,'settings')
    assert.ok(await page.locator('#env-captions').isChecked())
    await label.click()
    assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('ts:prefs:v1')).captions),false)
    console.log(name+' passed')
  }finally{
    await context?.close().catch(()=>{})
    rmSync(folder,{recursive:true,force:true})
  }
  /** A long line along with its voice, clear of all instruments. */
  async function captions(page){
    for(const view of ['passenger','cab']){
      await page.evaluate(view=>{
        trip.view(view)
        if(view==='cab'&&trip.sim.mode==='ride')trip.action('swap')
        trip.audio.pa.stop();trip.audio.pa.say('approach',trip.sim,.5,1)
      },view)
      await page.waitForFunction(()=>[...document.querySelectorAll('#heads-up>.glass')].some(e=>/이번|다음/.test(e.textContent)),null,{timeout:20000})
      await capture(page,'caption-'+view)
      const covered=await page.evaluate(()=>{
        const el=[...document.querySelectorAll('#heads-up>.glass')].find(e=>/이번|다음/.test(e.textContent)),a=el.getBoundingClientRect()
        const near=[...document.querySelectorAll('#game button,.trip-context,.speedo,.console,.next-stop,#state-pill,.touch-cab #driver')]
        return {share:a.width*a.height/innerWidth/innerHeight,inside:a.left>=0&&a.right<=innerWidth,over:near.filter(e=>!el.contains(e)&&e.checkVisibility({visibilityProperty:true,opacityProperty:true})).filter(e=>{
          const b=e.getBoundingClientRect()
          return b.width&&a.left<b.right-1&&a.right>b.left+1&&a.top<b.bottom-1&&a.bottom>b.top+1
        }).map(e=>e.id||e.className||e.textContent)}
      })
      assert.deepEqual(covered.over,[],name+' '+view)
      assert.ok(covered.inside&&covered.share<.06,name+' '+covered.share)
      if(view==='cab')await page.evaluate(()=>trip.action('swap'))
    }
  }
}
const wanted=process.argv.slice(2)
for(const name of wanted.length?wanted:Object.keys(sizes))await check(name)
assert.deepEqual(errors,[])
