// The web edition on a phone, at the moments that the interface test of the
// iOS app keeps pictures of (NativeGameTests).
//   node scripts/parity/phone.mjs OUT [BASE]
// docs/metal-parity/ios-scene.md tells how to compare them.
import {chromium} from 'playwright'
import {mkdirSync} from 'node:fs'
import {join} from 'node:path'

const [out,base='http://127.0.0.1:5390']=process.argv.slice(2)
// iPhone 17 Pro: points and safe areas.
const size={width:402,height:874},insets={top:62,right:0,bottom:34,left:0}
// The same file goes into the app as settings.json.
export const prefs={muted:true,quality:'high',shake:false,time:'12:00',weather:'clear'}
const trips={
  stop:['route=K3&station=옥수&dir=1','#drive'],
  saloon:['route=K2&station=강남&dir=1','#ride']
}
mkdirSync(out,{recursive:true})
const browser=await chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--use-angle=metal','--force-color-profile=srgb','--hide-scrollbars','--ignore-gpu-blocklist']})
try{
  for(const [name,[query,button]] of Object.entries(trips)){
    const context=await browser.newContext({viewport:size,deviceScaleFactor:3,isMobile:true,hasTouch:true,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block'})
    const page=await context.newPage()
    page.setDefaultTimeout(180000)
    await (await context.newCDPSession(page)).send('Emulation.setSafeAreaInsetsOverride',{insets})
    await page.addInitScript(p=>localStorage.setItem('ts:prefs:v1',JSON.stringify(p)),prefs)
    await page.goto(base+'/?'+query)
    await page.waitForSelector(button)
    await page.evaluate(()=>document.fonts.ready)
    await page.waitForTimeout(1500)
    // The offer to install the page has no counterpart in an app.
    const offer=page.locator('#install-dismiss')
    if(await offer.isVisible())await offer.click()
    await page.waitForTimeout(500)
    if(name==='stop')await page.screenshot({path:join(out,'select.png')})
    await page.click(button)
    await page.waitForSelector('[data-sheet=menu]',{state:'visible',timeout:60000}).catch(async e=>{
      await page.screenshot({path:join(out,name+'-failed.png')})
      throw e
    })
    await page.waitForFunction(()=>!document.querySelector('#loading:not([hidden])'))
    // As long as the test waits.
    await page.waitForTimeout(3500)
    await page.screenshot({path:join(out,name+'.png')})
    await context.close()
  }
}finally{await browser.close()}
