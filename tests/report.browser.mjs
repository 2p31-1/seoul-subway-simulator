// Run against npm run dev with node tests/report.browser.mjs [low|desk|tokyo].
// Follows the link for telling of a problem, at the start and in a trip. GitHub is answered from here: no request
// reaches it. With CAPTURE it leaves pictures and the addresses in that folder.
import assert from 'node:assert/strict'
import {existsSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {chromium} from 'playwright'

const touch={hasTouch:true,isMobile:true}
const cases={low:[667,375,touch,'/?route=K3&station=옥수'],desk:[1440,900,{},'/?route=K2&station=강남'],tokyo:[1280,800,{},'/tokyo.html?lang=en']}
const chosen=process.argv.slice(2),errors=[],addresses={}
const browser=await chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--enable-unsafe-swiftshader','--mute-audio']})
async function check(name){
  const [width,height,more,path]=cases[name]
  const context=await browser.newContext({viewport:{width,height},...more})
  await context.addInitScript(()=>{
    localStorage.setItem('seoul:install-guide:v1','1')
    localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day',quality:'low',volume:.5,muted:true}))
  })
  await context.routeWebSocket(/.*/,()=>{})
  const asked=[]
  await context.route(/^https:\/\/github\.com\//,route=>{
    asked.push({url:route.request().url(),referer:route.request().headers().referer})
    return route.fulfill({contentType:'text/html',body:'<title>issue</title>'})
  })
  const page=await context.newPage()
  page.on('pageerror',e=>errors.push(name+': '+e.message))
  await page.goto('http://127.0.0.1:'+(process.env.PORT||5287)+path)
  const follow=async what=>{
    const link=page.locator('#report')
    await link.scrollIntoViewIfNeeded()
    if(process.env.CAPTURE)await page.screenshot({path:join(process.env.CAPTURE,'web-'+name+'-'+what+'.png')})
    const box=await link.boundingBox()
    assert.ok(box.x>=0&&box.x+box.width<=width&&box.y>=0&&box.y+box.height<=height&&box.height>=42,name+' '+JSON.stringify(box))
    assert.ok(await link.evaluate(a=>{const r=a.getBoundingClientRect();return a.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))}),'nothing lies over it')
    const [tab]=await Promise.all([context.waitForEvent('page'),link.click()])
    await tab.waitForLoadState()
    assert.equal(await tab.evaluate(()=>window.opener),null)
    const {url,referer}=asked.pop()
    assert.equal(asked.length,0);assert.equal(referer,undefined)
    await page.bringToFront()
    await tab.close()
    assert.ok(url.length<6000)
    addresses[name+' '+what]=url
    const u=new URL(url)
    assert.equal(u.origin+u.pathname,'https://github.com/2p31-1/seoul-subway-simulator/issues/new')
    return {title:u.searchParams.get('title'),rows:Object.fromEntries([...u.searchParams.get('body').matchAll(/^- (.*?): (.*)$/gm)].map(m=>[m[1],m[2]]))}
  }
  if(name==='tokyo'){
    await page.locator('[data-do=settings]:visible').first().click()
    const {title,rows}=await follow('start')
    assert.match(title,/^Report a problem: /)
    assert.deepEqual(Object.keys(rows),['App','Device','System','Browser','Line','Direction','Station','Sound'])
    assert.ok(!/[ぁ-んァ-ヶ一-龠가-힣]/.test(title+Object.values(rows).join()),title)
  }else{
    await page.locator('#options').click()
    const start=await follow('start')
    assert.deepEqual(Object.keys(start.rows),['앱','기기','운영 체제','브라우저','노선','방향','역','소리'].filter(k=>k!=='운영 체제'||start.rows[k]))
    assert.equal(start.rows['역'],name==='low'?'옥수':'강남')
    await page.click('#env-done')
    await page.click('#ride')
    await page.waitForFunction(()=>document.querySelector('#loading').hidden&&document.querySelector('#pause-layer'),null,{timeout:180000})
    // As when another tab is in front, which a browser without windows does not tell.
    await page.evaluate(()=>{Object.defineProperty(document,'hidden',{value:true,configurable:true});document.dispatchEvent(new Event('visibilitychange'));delete document.hidden})
    await page.locator('#pause-layer [data-act=resume]').waitFor()
    await page.locator('#pause-layer [data-act=settings]').click()
    const trip=await follow('trip')
    assert.equal(trip.rows['시점'],'객실')
    assert.equal(trip.rows['역'],(name==='low'?'옥수':'강남')+' 정차 중')
    assert.equal(trip.title,name==='low'?'문제 신고: 3호선 오금행':'문제 신고: 2호선 내선순환')
    await page.click('#env-done')
    await page.locator('#pause-layer [data-act=resume]').click()
    assert.ok(await page.locator('#pause-layer').isHidden())
  }
  await context.close()
  console.log(name+' ok')
}
try{for(const name of chosen.length?chosen:Object.keys(cases))await check(name)}finally{await browser.close()}
if(process.env.CAPTURE)writeFileSync(join(process.env.CAPTURE,'web-addresses.json'),JSON.stringify(addresses,null,1))
assert.deepEqual(errors,[])
