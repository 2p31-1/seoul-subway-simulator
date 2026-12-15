import {chromium} from 'playwright'
import assert from 'node:assert/strict'
import {routes} from '../../src/seoul/network.ts'
import {mkdir} from 'node:fs/promises'

const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
const browser=await chromium.launch({executablePath:process.env.CHROME||undefined,args:['--enable-unsafe-swiftshader']})
try{
  await mkdir('outputs/seoul',{recursive:true})
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:'ko-KR'})
  const errors=[]
  page.on('pageerror',e=>{console.error(e);errors.push(e.message)})
  page.on('response',r=>{if(r.status()>=400)errors.push(r.url())})
  page.on('console',m=>{if(m.type()==='error'){console.error(m.text().slice(0,200));errors.push(m.text())}})
  await page.addInitScript(()=>localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day',quality:'low'})))
  await page.goto(base)
  const shot=async name=>page.screenshot({path:'outputs/seoul/'+name+'.jpg',quality:90})
  await page.click('#find')
  await page.fill('#sheet input','P177')
  await page.click('[data-place^="K1S:"]')
  assert.equal(await page.locator('#route').inputValue(),'K1S')
  await page.click('[data-key=K1]')
  await page.setViewportSize({width:390,height:844})
  await shot('mobile')
  await page.setViewportSize({width:1280,height:800})
  await shot('map')
  for(const key of process.argv.length>2?process.argv.slice(2):Object.keys(routes)){
    if(/^K[a-p]/.test(key))await page.selectOption('#regional',key.slice(0,2))
    else await page.click('[data-key='+key.slice(0,2)+']')
    await page.selectOption('#route',key)
    if(key==='K6')await page.selectOption('#station','39')
    const art=await page.locator('#s-vehicle img').evaluate(async img=>{
      await img.decode()
      return new URL(img.currentSrc).pathname.split('/').at(-1)
    })
    const variant={K1G:'1G-1',K2D:'2D',K2S:'2S',K9X:'9X'}[key]
    assert.equal(art,(variant??key[1])+'.webp',key+' vehicle preview')
    await page.click(key==='K1'?'#drive':'#ride')
    await page.waitForSelector('#loading[hidden]',{state:'attached',timeout:90000})
    assert.equal(await page.locator('#view').count(),1,key+' '+await page.locator('#toast').innerText())
    await page.waitForTimeout(450)
    await shot(key)
    if(key==='K1'){
      await page.keyboard.press('Space')
      await page.waitForFunction(()=>!document.querySelector('[data-act=power]').disabled)
      await page.keyboard.press('ArrowUp')
      await page.keyboard.press('ArrowUp')
      await page.waitForFunction(()=>Number(document.querySelector('#kmh').textContent)>0)
      await page.keyboard.press('g')
      await page.click('#resume')
    }
    await page.keyboard.press('4')
    await page.waitForTimeout(700)
    await shot(key+'-front')
    await page.keyboard.press('1')
    await page.waitForTimeout(400)
    await shot(key+'-cab')
    await page.keyboard.press('l')
    await page.locator('[data-act=route-close]').first().click()
    await page.keyboard.press('p')
    await page.click('[data-act=exit]')
    await page.waitForSelector('#s-map')
    console.log('PASS',key)
  }
  assert.deepEqual(errors,[])
}finally{await browser.close()}
