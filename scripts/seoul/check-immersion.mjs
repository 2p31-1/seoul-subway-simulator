// 주행 중 조작계가 3D 화면을 얼마나 가리는지 기기별로 잰다.
// 개발 서버를 띄운 뒤 실행한다.
//   PORT=5287 node scripts/seoul/check-immersion.mjs [기기 이름 일부 …]
//   OUT=<폴더>  화면과 가림 지도, result.json 저장    MIN=90  기준 미달이면 실패
//
// 방법: 캔버스를 감추고 바탕을 검정·흰색으로 바꿔 두 번 찍는다. 화소마다
// 불투명도 = 1 - (흰 바탕 - 검은 바탕) / 255 이므로 겹친 반투명 층과 글자
// 외곽선까지 합성 결과 그대로 잰다. 배경 흐림은 장면을 알아볼 수 없게 하므로
// 불투명도와 관계없이 그 상자 전체를 가린 것으로 센다.
import {chromium} from 'playwright'
import {mkdir,writeFile} from 'node:fs/promises'
import assert from 'node:assert/strict'

const root='http://127.0.0.1:'+(process.env.PORT||5287)
const out=process.env.OUT
const minimum=Number(process.env.MIN||0)
const only=process.argv.slice(2)

// CSS 픽셀 크기와 안전 영역 [위, 오른쪽, 아래, 왼쪽]. 홈 화면에 설치한 앱(전체 화면)
// 기준이며, 브라우저 탭 항목의 screen은 주소창을 포함한 기기 화면이다.
const devices=[
  ['iPhone SE 세로',375,667,[20,0,0,0]],['iPhone SE 가로',667,375,[0,0,0,0]],
  ['iPhone 15 세로',393,852,[59,0,34,0]],['iPhone 15 가로',852,393,[0,59,21,59]],
  ['iPhone 15 Pro Max 세로',430,932,[59,0,34,0]],['iPhone 15 Pro Max 가로',932,430,[0,59,21,59]],
  ['Pixel 8 세로',412,915,[40,0,0,0]],['Pixel 8 가로',915,412,[0,0,0,40]],
  ['iPad mini 세로',744,1133,[24,0,20,0]],['iPad mini 가로',1133,744,[24,0,20,0]],
  ['iPad Pro 13 세로',1024,1366,[24,0,20,0]],['iPad Pro 13 가로',1366,1024,[24,0,20,0]],
  ['320×568 세로',320,568,[0,0,0,0]],['568×320 가로',568,320,[0,0,0,0]],
  ['iPhone 15 Safari 세로',393,659,[0,0,0,0],[393,852]],['iPhone 15 Safari 가로',734,343,[0,0,0,0],[852,393]]
].filter(([name])=>!only.length||only.some(s=>name.includes(s)))

const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio']})
const errors=[]
try{
  const context=await browser.newContext({viewport:{width:393,height:852},deviceScaleFactor:2,isMobile:true,hasTouch:true,locale:'ko-KR'})
  const page=await context.newPage()
  const lab=await context.newPage()
  const cdp=await context.newCDPSession(page)
  page.setDefaultTimeout(90000)
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  await page.routeWebSocket(/.*/,()=>{})
  await page.addInitScript(()=>{
    localStorage.setItem('ts:prefs:v1',JSON.stringify({time:'12:00',weather:'clear',quality:'low',muted:true}))
    localStorage.setItem('seoul:install-guide:v1','1')
  })
  await page.route(/\/src\/game\.ts(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:await response.text()+`
      const begin=Game.prototype.begin
      Game.prototype.begin=function(){begin.call(this);cancelAnimationFrame(this.raf);window.trip=this}`})
  })

  async function start(){
    await page.goto(root+'/?route=K2&station=성수')
    await page.evaluate(()=>window.trip=undefined)
    await page.click('#drive')
    await page.waitForFunction(()=>window.trip?.stage==='on')
    await page.addStyleTag({content:`*,:before,:after{transition:none!important;animation:none!important}
      [data-bare] #view{visibility:hidden!important}[data-bare=black] #game{background:#000!important}[data-bare=white] #game{background:#fff!important}`})
  }
  const draw=()=>page.evaluate(()=>{
    const t=window.trip
    t.hud.update(1);t.hud.touch?.settle();t.world.resize();t.world.render()
  })
  const run=(seconds,notch)=>page.evaluate(([seconds,notch])=>{
    const {sim}=window.trip
    if(notch!==undefined)sim.setNotch(notch)
    for(let i=0;i<seconds*10;i++)sim.step(.1)
  },[seconds,notch])
  const view=mode=>page.evaluate(mode=>window.trip.view(mode),mode)
  const depart=async()=>{await page.evaluate(()=>window.trip.action('door'));await run(4.5)}

  async function measure(){
    const shots=[]
    for(const tone of ['black','white']){
      await page.evaluate(tone=>document.documentElement.dataset.bare=tone,tone)
      shots.push((await page.screenshot()).toString('base64'))
    }
    const blurred=await page.evaluate(()=>{
      delete document.documentElement.dataset.bare
      return [...document.querySelectorAll('#game *')].filter(el=>
        getComputedStyle(el).backdropFilter!=='none'&&el.checkVisibility({visibilityProperty:true,opacityProperty:true})
      ).map(el=>{const r=el.getBoundingClientRect();return [r.x,r.y,r.width,r.height]})
    })
    return lab.evaluate(async([shots,blurred])=>{
      const read=async data=>{
        const bitmap=await createImageBitmap(await (await fetch('data:image/png;base64,'+data)).blob())
        const canvas=new OffscreenCanvas(bitmap.width,bitmap.height),g=canvas.getContext('2d')
        g.drawImage(bitmap,0,0)
        return g.getImageData(0,0,bitmap.width,bitmap.height)
      }
      const [black,white]=await Promise.all(shots.map(read))
      const {width,height}=black,n=width*height
      const cover=new Float32Array(n)
      for(let i=0;i<n;i++){
        let seen=0
        for(let c=0;c<3;c++)seen+=white.data[i*4+c]-black.data[i*4+c]
        cover[i]=Math.max(0,1-seen/765)
      }
      for(const [x,y,w,h] of blurred)
        for(let j=Math.max(0,Math.round(y*2));j<Math.min(height,(y+h)*2);j++)
          cover.fill(1,j*width+Math.max(0,Math.round(x*2)),j*width+Math.min(width,Math.round((x+w)*2)))
      let sum=0,touched=0
      for(let i=0;i<n;i++){
        sum+=cover[i];if(cover[i]>.1)touched++
        const v=255-Math.round(cover[i]*255)
        black.data[i*4]=255;black.data[i*4+1]=black.data[i*4+2]=v;black.data[i*4+3]=255
      }
      const canvas=new OffscreenCanvas(width,height)
      canvas.getContext('2d').putImageData(black,0,0)
      const bytes=new Uint8Array(await (await canvas.convertToBlob({type:'image/jpeg',quality:.8})).arrayBuffer())
      let map='';for(const b of bytes)map+=String.fromCharCode(b)
      return {visible:100*(1-sum/n),clear:100*(1-touched/n),map:btoa(map)}
    },[shots,blurred])
  }

  const results=[]
  if(out)await mkdir(out,{recursive:true})
  async function survey(state,before,after){
    for(const [name,width,height,[top,right,bottom,left],screen] of devices){
      await page.setViewportSize({width,height})
      await cdp.send('Emulation.setSafeAreaInsetsOverride',{insets:{top,right,bottom,left,topMax:top,rightMax:right,bottomMax:bottom,leftMax:left}})
      await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
      await draw()
      await before?.()
      const {map,...reading}=await measure()
      const share=screen?width*height/(screen[0]*screen[1]):1
      const canvas=await page.evaluate(()=>{const r=document.querySelector('#view').getBoundingClientRect();return r.width*r.height/(innerWidth*innerHeight)})
      results.push({state,device:name,...reading,screen:reading.visible*share*canvas})
      if(out){
        const file=out+'/'+name.replaceAll(' ','-')+'_'+state
        await page.screenshot({path:file+'.jpg',quality:86})
        await writeFile(file+'.cover.jpg',Buffer.from(map,'base64'))
      }
      await after?.()
    }
  }
  // 정차 중에는 문이 열려 있고, 주행 장면은 같은 위치에서 시점만 바꾼다.
  await start()
  await survey('정차')
  await depart()
  await run(24,4)
  await run(1,0)
  await survey('운전실')
  let finger
  await survey('터치운전',async()=>{
    const box=await page.locator('[data-act=brake]').boundingBox()
    finger=[{x:box.x+box.width/2,y:box.y+box.height/2}]
    await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:finger})
    await page.evaluate(()=>window.trip.hud.update(1))
  },async()=>{
    await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]})
    await page.evaluate(()=>window.trip.sim.setNotch(0))
  })
  for(const [mode,label] of [['front','전방'],['passenger','객실'],['drone','드론']]){
    await view(mode)
    await survey(label)
  }
  await start()
  await depart()
  await page.evaluate(()=>window.trip.action('ato'))
  await run(22)
  assert.ok(await page.evaluate(()=>window.trip.sim.ato&&window.trip.sim.speed>5),'ATO 주행 상태가 아님')
  await survey('ATO')

  const states=[...new Set(results.map(r=>r.state))]
  const table=key=>['| 기기 | '+states.join(' | ')+' |','|---|'+states.map(()=>'---:|').join(''),
    ...devices.map(([name])=>'| '+name+' | '+states.map(s=>results.find(r=>r.device===name&&r.state===s)[key].toFixed(1)).join(' | ')+' |')].join('\n')
  const report='3D 가시 비율(%) · 불투명도 가중\n\n'+table('visible')+'\n\n손대지 않은 화소 비율(%) · 불투명도 10% 이하\n\n'+table('clear')+
    (devices.some(d=>d[4])?'\n\n기기 화면 전체 대비(%) · 브라우저 주소창 포함\n\n'+table('screen'):'')
  console.log(report)
  if(out){
    await writeFile(out+'/result.json',JSON.stringify(results,null,1))
    await writeFile(out+'/result.md',report+'\n')
  }
  assert.deepEqual(errors,[])
  const low=results.filter(r=>r.visible<minimum)
  assert.deepEqual(low.map(r=>r.device+' '+r.state+' '+r.visible.toFixed(1)),[],'기준 '+minimum+'% 미달')
}finally{await browser.close()}
