// Run against the development server. The shipped game has no camera debug API.
import assert from 'node:assert/strict'
import {mkdir} from 'node:fs/promises'
import {chromium} from 'playwright'

const root='http://127.0.0.1:'+(process.env.PORT||5287)
const dest=process.env.CAPTURE_DIR||'outputs/seoul/icons'
const quality=process.env.QUALITY||'low'
const sights=[
  // The Lotte World Tower is 10,066 m from the first camera, 8,266 m from Oksu.
  ['Kc','옥수','ichon',[1100,217,4225],[11020,204,5933]],
  ['Kc','옥수','oksu',[3400,110,2730],[11020,130,5933]],
  ['K7','자양','jayang',[7690,171,4170],[904,234,1643]]
]
await mkdir(dest,{recursive:true})
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--mute-audio']})
const errors=[]
try{
  for(const route of process.argv.length>2?process.argv.slice(2):['Kc','K7']){
    const shots=sights.filter(s=>s[0]===route)
    assert.ok(shots.length,'Expected Kc or K7')
    for(const [light,weather] of [['day','clear'],['night','clear'],['day','fog']]){
      const page=await browser.newPage({viewport:{width:1152,height:656}})
      page.setDefaultTimeout(90000)
      page.on('pageerror',e=>errors.push(e.message))
      page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
      await page.routeWebSocket(/.*/,()=>{})
      await page.route(/\/src\/game\.ts/,async r=>{
        const response=await r.fetch()
        await r.fulfill({response,body:(await response.text()).replace('begin() {','begin() {window.metrosim=this;')})
      })
      await page.addInitScript(opts=>localStorage.setItem('ts:prefs:v1',JSON.stringify(opts)),{light,weather,quality,muted:true})
      await page.goto(root+'/?'+new URLSearchParams({route,station:shots[0][1],dir:'1'}))
      await page.click('#drive')
      await page.waitForFunction(()=>window.metrosim?.stage==='on')
      await page.keyboard.press('h')
      await page.keyboard.press('9')
      for(const [,,name,eye,target] of shots){
        const tag=[name,quality,light,weather].join('-')
        await page.evaluate(async ([eye,target])=>{
          const game=window.metrosim,w=game.world
          game.stage='pause'
          const x=target[0]-eye[0],y=target[1]-eye[1],z=target[2]-eye[2]
          w.flight.position.set(...eye)
          w.flight.person.yaw=Math.atan2(-x,-z)
          w.flight.person.pitch=Math.atan2(y,Math.hypot(x,z))
          w.fov=-36
          for(let i=0;i<4;i++){
            w.render()
            await new Promise(resolve=>setTimeout(resolve,170))
          }
        },[eye,target])
        await page.screenshot({path:dest+'/'+tag+'.jpg',quality:92})
        const stats=await page.evaluate(async ()=>{
          const {scene,renderer,camera}=window.metrosim.world
          const icons=scene.getObjectByName('Seoul landmarks')
          const houses=scene.getObjectByName('Seoul distant buildings')
          const bridges=scene.getObjectByName('Han bridge silhouettes')
          const decks=bridges.children.filter(item=>item.visible).map(item=>item.name)
          const {seoulIcon}=await import('/src/scene/seoul-icons.ts')
          let overlaps=0
          if(houses?.visible){
            const matrix=houses.instanceMatrix.array
            for(let i=0;i<houses.count;i++)
              if(seoulIcon(matrix[i*16+12],matrix[i*16+14],true))overlaps++
          }
          // Compare pixels of the same paused scene with each layer withheld.
          // Bypass film grain and animation so a single moving pixel cannot
          // be counted as a bridge, and avoid JPEG compression differences.
          const gl=renderer.getContext(),w=gl.drawingBufferWidth,h=gl.drawingBufferHeight
          function frame(){
            renderer.render(scene,camera)
            const pixels=new Uint8Array(w*h*4)
            gl.readPixels(0,0,w,h,gl.RGBA,gl.UNSIGNED_BYTE,pixels)
            return pixels
          }
          const full=frame()
          function contribution(obj,center=false){
            if(!obj?.visible)return 0
            obj.visible=false
            const off=frame()
            obj.visible=true
            let count=0
            for(let j=0;j<full.length;j+=4){
              if(center&&(Math.abs(j/4%w-w/2)>w*.016||Math.abs(Math.floor(j/4/w)-h/2)>h*.15))continue
              if(Math.abs(full[j]-off[j])+Math.abs(full[j+1]-off[j+1])+Math.abs(full[j+2]-off[j+2])>15)count++
            }
            return count
          }
          return {far:camera.far,decks,overlaps,landmark:contribution(icons,true),
            buildings:contribution(houses),bridges:contribution(bridges)}
        })
        const {decks,...summary}=stats
        console.log(JSON.stringify({tag,...summary,decks:decks.length}))
        assert.deepEqual(errors,[])
        assert.equal(stats.overlaps,0,tag+' duplicated landmark')
        assert.equal(new Set(decks).size,decks.length,tag+' duplicated bridge')
        if(route==='K7')assert.ok(!decks.includes('청담대교'),tag+' duplicate of the active railway')
        if(weather==='clear'){
          assert.ok(decks.includes('한강대교 북단')&&decks.includes('한강대교 남단'),tag+' missing Hangang crossing')
          assert.ok(stats.far>10100&&stats.landmark>12&&stats.buildings>500&&stats.bridges>20,tag)
        }else{
          assert.equal(stats.buildings,0,tag)
          assert.equal(stats.landmark,0,tag+' silhouette showing through fog')
        }
      }
      await page.close()
    }
  }
}finally{await browser.close()}
