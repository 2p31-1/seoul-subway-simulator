// Paired visual regression captures against the local Vite server.
// node scripts/seoul/check-day-night.mjs [K7 Ke ...]
import assert from 'node:assert/strict'
import {mkdir} from 'node:fs/promises'
import {chromium} from 'playwright'

const samples=[
  ['Kc','이촌',1,711,'front'],['Kc','서빙고',-1,333,'drone'],
  ['Kc','서빙고',1,934,'window'],['Kc','한남',-1,515,'exterior'],
  ['Kc','옥수',1,0,'front'],['Kc','옥수',-1,0,'drone'],
  ['Kc','응봉',1,450,'front'],['Kc','왕십리',-1,0,'passenger'],
  ['K3','옥수',-1,0,'exterior'],['K3','옥수',1,0,'front'],
  ['K7','자양',1,0,'exterior'],['K7','자양',-1,0,'passenger'],
  ['K7','자양',1,630,'drone'],['K1','용산',1,0,'drone'],
  ['K1','용산',1,0,'free'],['K4','한대앞',1,0,'drone'],
  ['Kd','한대앞',-1,0,'passenger'],['K2','시청',1,0,'exterior'],
  ['K1','남영',1,-693,'front'],['K1G','영등포',1,0,'front'],
  ['K1','신도림',1,350,'front'],['K1','구로',1,295,'front'],
  ['K1S','구로',1,595,'cab'],['K1','구로',1,-315,'front'],
  ['K1','구일',-1,208,'front'],['K1','오류동',1,0,'exterior'],
  ['K1','부평',-1,375,'cab'],['K1','동인천',1,-100,'front'],
  ['K9','김포공항',1,0,'exterior'],['K9','김포공항',-1,175,'front'],
  ['Ke','김포공항',1,0,'exterior'],['Ke','김포공항',-1,146,'cab'],
  ['K9','가양',1,0,'exterior'],['K9X','가양',-1,0,'exterior'],
  ['K9','공항시장',1,240,'front'],['K9','국회의사당',1,40,'front'],
  ['K9','여의도',1,289,'front'],['K9','샛강',1,578,'front'],['K9','샛강',1,677,'front'],
  ['K9','석촌',1,233,'front'],['Kg','판교',1,820,'front'],
  ['K1','용산',1,180,'cab'],['K1','노량진',-1,1020,'front'],
  ['K1','연천',1,2800,'front'],['K1','전곡',-1,2000,'front'],
  ['K1G','광명',-1,0,'exterior'],['K1G','금천구청',1,-290,'front'],
  ['K2','강남',1,0,'cab'],['K2','성수',-1,0,'passenger'],
  ['K4','남태령',1,400,'cab'],['K5','방화',1,0,'passenger'],
  ['K7','장암',1,0,'front'],['K7','도봉산',-1,0,'exterior'],
  ['K7','자양',1,440,'front'],['K7','자양',1,720,'front'],['K7','청담',-1,-588,'front'],['K7','청담',-1,-400,'cab'],
  ['K8','남위례',1,0,'exterior'],['K8','남위례',-1,136,'front'],
  ['Ke','디지털미디어시티',1,2850,'front'],['Ke','마곡나루',-1,-3200,'front'],
  ['Ke','마곡나루',-1,2050,'front'],['Ke','청라국제도시',1,4200,'cab'],
  ['Ke','영종',-1,-4150,'front'],['Ke','인천공항1터미널',1,0,'exterior'],
  ['Ke','인천공항2터미널',-1,0,'front'],['Kd','사리',-1,112,'front'],
  ['Kd','사리',1,0,'exterior'],['Kc','풍산',1,310,'front'],
  ['Kc','능곡',1,580,'front'],['Kc','운길산',1,800,'front'],
  ['Kc','양수',-1,790,'cab'],['Kf','가평',1,940,'front'],
  ['K1','동두천',1,120,'front'],['K9','개화',1,310,'front'],
  ['Kf','신내',1,550,'front'],['Kf','마석',1,220,'front'],
  ['K2','뚝섬',1,0,'exterior'],['K2D','신도림',1,0,'exterior'],
  ['K2S','용답',1,0,'exterior'],['K3','대곡',1,0,'exterior'],
  ['K4','한성대입구',1,0,'exterior'],['K5','방화',1,0,'exterior'],
  ['K6','신내',-1,0,'exterior'],['Kc','문산',1,0,'exterior'],
  ['Ka','검단호수공원',1,0,'exterior'],['Kb','검단오류',1,0,'exterior'],
  ['Kf','가평',1,0,'exterior'],['Kg','광교',-1,0,'exterior'],
  ['Kh','여주',-1,0,'exterior'],['Ki','일산',1,0,'exterior'],
  ['Kj','발곡',1,0,'exterior'],['Kk','기흥',1,0,'exterior'],
  ['Kl','북한산우이',1,0,'exterior'],['Km','양촌',1,0,'exterior'],
  ['Kn','샛강',1,0,'exterior'],['KoS','수서',1,0,'exterior'],
  ['Kp','장기주차장',1,0,'exterior'],
]
const routes=new Set(process.argv.slice(2))
const dest=process.env.CAPTURE_DIR||'outputs/seoul/lighting'
const quality=process.env.QUALITY||'high'
const weather=process.env.WEATHER||'clear'
const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
let failed=0,count=0
try{
  await mkdir(dest,{recursive:true})
  for(const [key,station,dir,offset,view] of samples){
    if(routes.size&&!routes.has(key))continue
    const tag=[key,station,dir,offset,view,quality,weather].join('_')
    const page=await browser.newPage({viewport:{width:1280,height:760},locale:'ko-KR'})
    const errors=[]
    try{
      page.setDefaultTimeout(60000)
      page.on('pageerror',e=>errors.push(e.message))
      page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,300))})
      await page.routeWebSocket(/.*/,()=>{})
      await page.addInitScript(p=>localStorage.setItem('ts:prefs:v1',JSON.stringify(p)),{quality,weather,muted:true,light:'day'})
      // Inject only into this tab so production builds expose no game object.
      await page.route(/\/src\/game\.ts/,async route=>{
        const response=await route.fetch()
        const body=(await response.text()).replace('begin() {','begin() {window.__lightingGame=this;window.__lightingPrefs=prefs;')
        await route.fulfill({response,body})
      })
      await page.goto(base+'/?'+new URLSearchParams({route:key,station,dir:String(dir)}))
      await page.click('#drive')
      await page.waitForFunction(()=>['on','pause'].includes(window.__lightingGame?.stage))
      await page.keyboard.press('h')
      const results=[]
      for(const light of ['day','night']){
        const state=await page.evaluate(async ({offset,view,light})=>{
          const g=window.__lightingGame,s=g.sim,w=g.world
          g.stage='pause'
          const prefs=window.__lightingPrefs
          prefs.light=light
          s.position=(offset<0?s.target:s.current).d+offset
          w.switchTo(view)
          w.updateSettings()
          for(let i=0;i<5;i++){
            w.render()
            await new Promise(r=>setTimeout(r,180))
          }
          w.render()
          const canvas=document.createElement('canvas')
          canvas.width=96;canvas.height=54
          const ctx=canvas.getContext('2d')
          ctx.drawImage(w.renderer.domElement,0,0,96,54)
          const {data}=ctx.getImageData(0,0,96,54)
          let sum=0,min=255,max=0
          for(let i=0;i<data.length;i+=4){
            const l=.2126*data[i]+.7152*data[i+1]+.0722*data[i+2]
            sum+=l;min=Math.min(min,l);max=Math.max(max,l)
          }
          return {light:w.day,mode:w.mode,station:s.current.stop.name,position:s.position,
            xyz:w.camera.position.toArray(),mean:sum*4/data.length,range:max-min,
            calls:w.renderer.info.render.calls,triangles:w.renderer.info.render.triangles}
        },{offset,view,light})
        await page.screenshot({path:dest+'/'+tag+'_'+light+'.jpg',quality:92})
        results.push(state)
        assert.equal(state.station,station)
        assert.equal(state.light,light)
        assert.equal(state.mode,view)
        assert.ok(state.range>10&&state.mean>1&&state.mean<254,JSON.stringify(state))
      }
      assert.deepEqual(errors,[])
      assert.equal(results[0].position,results[1].position)
      assert.ok(Math.hypot(...results[0].xyz.map((v,i)=>v-results[1].xyz[i]))<.1,'camera drift')
      console.log(JSON.stringify({tag,results}))
      count++
    }catch(e){
      failed++
      console.error(tag,errors,e.message)
    }finally{await page.close()}
  }
  assert.ok(count>0&&failed===0,JSON.stringify({count,failed}))
}finally{await browser.close()}
