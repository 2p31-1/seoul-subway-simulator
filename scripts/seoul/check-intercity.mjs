// Run on Vite. Optional arguments select models, e.g. check-intercity.mjs ktx itx.
// The player is stopped northbound. Each time is seconds past Monday midnight
// in Korea, chosen so an oncoming train passes the front camera.
import assert from 'node:assert/strict'
import {mkdir} from 'node:fs/promises'
import {chromium} from 'playwright'

const samples=[
  ['mugunghwa','K1S','안양','1151',25157.22,-.19],
  ['itx','K1S','안양','1001',22688.95,-.19],
  ['ktx','K1','용산','1',18952.59,.21],
  ['sancheon','K1G','광명','201',19276.35,-.94],
  ['eum','Kc','중랑','801',19894.85,-.82],
  ['cheongryong','K1','용산','21',32427.76,.21]
]
const filters=new Set(process.argv.slice(2))
const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
const dest=process.env.CAPTURE_DIR||'outputs/seoul/intercity'
const quality=process.env.QUALITY||'high'
const weather=process.env.WEATHER||'clear'
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
let count=0,failed=0
try{
  await mkdir(dest,{recursive:true})
  for(const [kind,key,station,number,time,yaw] of samples){
    if(filters.size&&!filters.has(kind))continue
    const tag=[kind,number,key,station,quality,weather].join('_')
    const page=await browser.newPage({viewport:{width:1280,height:760},locale:'ko-KR'})
    const errors=[]
    try{
      page.setDefaultTimeout(60000)
      page.on('pageerror',e=>errors.push(e.message))
      page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,400))})
      await page.routeWebSocket(/.*/,()=>{})
      await page.addInitScript(p=>localStorage.setItem('ts:prefs:v1',JSON.stringify(p)),{quality,weather,muted:true,light:'day'})
      // Only expose the game to this tab. Leave the production bundle untouched.
      await page.route(/\/src\/game\.ts/,async route=>{
        const response=await route.fetch()
        const body=(await response.text()).replace('begin() {','begin() {window.__intercityGame=this;window.__intercityPrefs=prefs;')
        await route.fulfill({response,body})
      })
      await page.goto(base+'/?'+new URLSearchParams({route:key,station,dir:'-1'}))
      await page.click('#drive')
      await page.waitForFunction(()=>['on','pause'].includes(window.__intercityGame?.stage))
      await page.keyboard.press('h')
      const results=[]
      for(const light of ['day','night']){
        const state=await page.evaluate(async ({kind,number,time,light,yaw})=>{
          const g=window.__intercityGame,s=g.sim,w=g.world
          g.stage='pause'
          Object.assign(window.__intercityPrefs,{light,time:''})
          s.environmentStart=Date.UTC(2026,0,4,15)+(time-s.elapsed)*1000
          s.position=s.current.d
          w.switchTo('front')
          w.rot.x=yaw
          w.fov=-37
          w.updateSettings()
          for(let i=0;i<5;i++){
            w.render()
            await new Promise(resolve=>requestAnimationFrame(resolve))
          }
          const selected=[...w.intercity.models].find(([path])=>path.kind===kind&&path.number===number&&path.forward===-1)
          if(!selected)throw Error('Expected train '+number+', found '+[...w.intercity.models.keys()].map(p=>p.number))
          const cars=selected[1].cars.filter(car=>car.visible)
          if(!cars.length)throw Error('No visible cars')
          // Compare the exact same frame with and without this train. Scene
          // membership or Three.js visible alone cannot detect an occlusion.
          const canvas=document.createElement('canvas')
          const ctx=canvas.getContext('2d',{willReadFrequently:true})
          canvas.width=640;canvas.height=380
          function pixels(){
            w.film.render(w.scene,w.camera)
            ctx.drawImage(w.renderer.domElement,0,0,640,380)
            return ctx.getImageData(0,0,640,380).data
          }
          for(const car of cars)car.visible=false
          const without=pixels()
          for(const car of cars)car.visible=true
          const withTrain=pixels()
          let changed=0,brightness=0
          for(let i=0;i<withTrain.length;i+=4){
            const delta=Math.abs(withTrain[i]-without[i])+Math.abs(withTrain[i+1]-without[i+1])+Math.abs(withTrain[i+2]-without[i+2])
            if(delta>30){
              changed++
              brightness+=.2126*withTrain[i]+.7152*withTrain[i+1]+.0722*withTrain[i+2]
            }
          }
          return {light:w.day,station:s.current.stop.name,dir:s.course.dir,position:s.position,
            camera:w.camera.position.toArray(),lead:cars[0].position.toArray(),cars:cars.length,changed,
            brightness:brightness/changed}
        },{kind,number,time,light,yaw})
        await page.screenshot({path:dest+'/'+tag+'_'+light+'.jpg',quality:94})
        results.push(state)
        assert.equal(state.light,light)
        assert.equal(state.station,station)
        assert.equal(state.dir,-1)
        assert.ok(state.changed>1000,'train occluded '+JSON.stringify(state))
      }
      assert.deepEqual(errors,[])
      assert.equal(results[0].position,results[1].position)
      assert.deepEqual(results[0].camera,results[1].camera)
      assert.deepEqual(results[0].lead,results[1].lead)
      assert.notEqual(results[0].brightness,results[1].brightness,'unchanged train lighting')
      count++
      console.log(JSON.stringify({tag,time,results}))
    }catch(e){
      failed++
      console.error(tag,errors,e.message)
    }finally{await page.close()}
  }
  assert.ok(count>0&&failed===0,JSON.stringify({count,failed}))
}finally{await browser.close()}
