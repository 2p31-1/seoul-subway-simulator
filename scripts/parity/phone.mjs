// The web edition on a phone or a tablet, at the moments that PictureTests of
// the iOS app keeps pictures of.
//   node scripts/parity/phone.mjs OUT [BASE] [phone|small|tablet|mini] [NAME...]
// docs/metal-parity/ios-scene.md tells how to compare them.
import {chromium} from 'playwright'
import {mkdirSync} from 'node:fs'
import {join} from 'node:path'

const [out,base='http://127.0.0.1:5390',kind='phone',...only]=process.argv.slice(2)
// Points and safe areas upright and on the side: iPhone 17 Pro, iPhone SE,
// iPad Air 11, iPad mini.
const device={
  phone:{size:{width:402,height:874},scale:3,upright:{top:62,right:0,bottom:34,left:0},wide:{top:0,right:62,bottom:20,left:62}},
  small:{size:{width:375,height:667},scale:2,upright:{top:0,right:0,bottom:0,left:0},wide:{top:0,right:0,bottom:0,left:0}},
  tablet:{size:{width:820,height:1180},scale:2,upright:{top:0,right:0,bottom:20,left:0},wide:{top:0,right:0,bottom:20,left:0}},
  mini:{size:{width:744,height:1133},scale:2,upright:{top:0,right:0,bottom:20,left:0},wide:{top:0,right:0,bottom:20,left:0}}
}[kind]
// The same file goes into the app as settings.json.
export const prefs={muted:true,quality:'high',shake:false,time:'12:00',weather:'clear'}

const button=(page,name)=>page.getByRole('button',{name}).and(page.locator(':visible')).first()
// `both` keeps a picture upright and one on the side, with the names of the
// buttons if asked: they fade four seconds after the last touch.
const tours={
  async select(page,both){
    // The lists are the system's own in a browser and not in its pictures.
    await both('select')
  },
  async drive(page,both){
    await page.click('#drive')
    await opened(page)
    await both('stop',true)
    for(const [name,steps] of [['menu',['메뉴']],['views',['시점']],['pause',['메뉴','일시 정지']]]){
      await wake(page)
      for(const step of steps)await button(page,step).click()
      await both(name)
      if(name==='pause')await button(page,'계속 운행').click()
      else await wake(page)
      await page.waitForTimeout(1000)
    }
    await wake(page)
    await button(page,'메뉴').click()
    await button(page,'설정').click()
    await both('settings')
  },
  async ride(page,both){
    await page.click('#ride')
    await opened(page)
    await both('saloon',true)
  }
}
const queries={select:'route=K3&station=옥수&dir=1',drive:'route=K3&station=옥수&dir=1',ride:'route=K2&station=강남&dir=1'}
const wake=page=>page.touchscreen.tap(page.viewportSize().width*.5,page.viewportSize().height*.4)
async function opened(page){
  await page.waitForSelector('[data-sheet=menu]',{state:'visible',timeout:60000})
  await page.waitForFunction(()=>!document.querySelector('#loading:not([hidden])'))
  // As long as the test waits.
  await page.waitForTimeout(2500)
}

mkdirSync(out,{recursive:true})
const browser=await chromium.launch({...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),headless:true,
  args:['--mute-audio','--use-angle=metal','--force-color-profile=srgb','--hide-scrollbars','--ignore-gpu-blocklist']})
try{
  for(const [name,tour] of Object.entries(tours)){
    if(only.length&&!only.includes(name))continue
    const context=await browser.newContext({viewport:device.size,deviceScaleFactor:device.scale,isMobile:true,hasTouch:true,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block'})
    const page=await context.newPage(),cdp=await context.newCDPSession(page)
    page.setDefaultTimeout(180000)
    const turn=async wide=>{
      const {width,height}=device.size
      await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:wide?device.wide:device.upright})
      await page.setViewportSize(wide?{width:height,height:width}:{width,height})
    }
    await turn(false)
    await page.addInitScript(p=>{
      localStorage.setItem('ts:prefs:v1',JSON.stringify(p))
      // As in Safari on an iPhone, and as in an app.
      Object.defineProperty(Document.prototype,'fullscreenEnabled',{get:()=>false})
    },prefs)
    await page.goto(base+'/?'+queries[name])
    await page.waitForSelector('#drive')
    await page.evaluate(()=>document.fonts.ready)
    await page.waitForTimeout(1500)
    // The offer to install the page has no counterpart in an app.
    const offer=page.locator('#install-dismiss')
    if(await offer.isVisible())await offer.click()
    await page.waitForTimeout(500)
    try{
      await tour(page,async (picture,names=false)=>{
        if(names)await wake(page)
        await page.waitForTimeout(1000)
        await page.screenshot({path:join(out,picture+'.png')})
        await turn(true)
        await page.waitForTimeout(1000)
        if(names)await wake(page)
        await page.waitForTimeout(1000)
        await page.screenshot({path:join(out,picture+'-wide.png')})
        await turn(false)
        await page.waitForTimeout(2000)
      })
    }catch(e){
      await page.screenshot({path:join(out,name+'-failed.png')})
      throw e
    }
    await context.close()
  }
}finally{await browser.close()}
