// Run against npm run dev. CAPTURE_DIR must not contain the requested JPEGs.
// node scripts/seoul/readme-web.mjs [--list | map hanyang-campus ...]
import assert from 'node:assert/strict'
import {mkdir,mkdtemp,readFile,writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {chromium} from 'playwright'

// As in check-day-night.mjs, negative offsets are relative to the next stop.
function scene(route,station,dir,view,width,height,offset=0,light='day',weather='clear'){
  return {route,station,dir,view,width,height,offset,light,weather}
}
const gallery=(route,station,dir,view,offset,light,weather)=>
  scene(route,station,dir,view,1920,1080,offset,light,weather)
const tunnel=(station,offset,width=1280,height=720)=>
  scene('K9',station,1,'front',width,height,offset)
const presets={
  map:scene('K1','용산',1,'map',1440,900),
  diagram:scene('K9','가양',1,'diagram',1280,800,0,'real'),
  noryangjin:scene('K1','용산',1,'front',1360,800,2440),
  'noryangjin-yard':scene('K1','용산',1,'front',1360,800,2414),
  'noryangjin-night':scene('K1','용산',1,'front',1360,800,2440,'night'),
  'yongsan-drone':scene('K1','용산',1,'drone',1360,800),
  'yongsan-south':scene('K1','용산',1,'free',1360,800),
  'yongsan-north':scene('K1','남영',1,'front',1200,700,-693),
  'yeouido-box':tunnel('여의도',289),
  'saetgang-arch':tunnel('샛강',578),
  'saetgang-vent':tunnel('샛강',677,1200,700),
  'gonghang-divider':tunnel('공항시장',240,1280,760),
  'seokchon-shield':tunnel('석촌',233),
  'pangyo-rbar':scene('Kg','판교',1,'front',1200,700,820),
  'kg-saloon':{...scene('Kg','강남',1,'passenger',1440,810),time:'08:00'},
  'hanyang-boarding':{...scene('K2','한양대',1,'passenger',1440,900),time:'08:07',hud:true},
  'drive-guide':{...scene('K9X','김포공항',1,'cab',1366,768),time:'05:30',run:'E9504',hud:true},
  'yeouido-glide':{...scene('K5','여의도',1,'glide',1360,800,0,'night'),hud:true},
  seongsu:scene('K2','성수',-1,'passenger',1320,770),
  'arex223-saloon':{...scene('Ke','검암',1,'passenger',1440,860),time:'08:10',hud:true},
  'jayang-drone':scene('K7','자양',1,'drone',1360,800),
  cheongdam:scene('K7','자양',1,'front',1280,760,440),
  'hannam-train':scene('Kc','한남',-1,'exterior',1280,760,515),
  namwirye:gallery('K8','남위례',-1,'exterior',0,'day'),
  jangam:gallery('K7','장암',1,'front',0,'night','snow'),
  'airport-t1':gallery('Ke','인천공항1터미널',1,'exterior',0,'day'),
  gwangmyeong:gallery('K1G','광명',-1,'exterior',0,'night'),
  dangsan:gallery('K2','당산',1,'front',625,'day'),
  'dongjak-night':gallery('K4','동작',-1,'front',848,'night'),
  soraepogu:gallery('Kd','소래포구',-1,'exterior',690,'day','cloudy'),
  sinnae:gallery('K6','신내',-1,'front',0,'night','rain'),
  ungilsan:gallery('Kc','운길산',1,'front',576,'day'),
  dmc:gallery('Ke','디지털미디어시티',1,'front',3240,'night'),
  gwanghwamun:gallery('K5','광화문',1,'exterior',0,'day'),
  gayang:scene('K9','가양',1,'exterior',1200,700,0,'night'),
  gapyeong:gallery('Kf','가평',1,'front',1670,'day'),
  uijeongbu:gallery('Kj','의정부시청',1,'exterior',0,'night'),
  giheung:gallery('Kk','기흥',1,'front',260,'day'),
  oksu:gallery('K3','옥수',1,'exterior',236,'night')
}
// Frozen free-camera poses (x, y, z, yaw, pitch) from check-campus.mjs.
for(const [name,pose] of Object.entries({
  portal:[5792,25,1041,.106,.015],
  windows:[5803,25,1170,2.36,0],
  wall:[5814,25,1170,-2.36,0],
  road:[5720,66,1120,-.79,-.38],
  campus:[5850,185,1270,-.75,-.60]
})){
  presets['hanyang-'+name]={...scene('K2','한양대',-1,'free',1280,760),pose}
}
// Oksu eye and look vector from check-icons.mjs.
for(const light of ['day','night']){
  presets['oksu-'+light]={...scene('Kc','옥수',1,'free',1152,656,0,light),
    pose:[3400,110,2730,Math.atan2(-7620,-3203),Math.atan2(20,Math.hypot(7620,3203))],fov:-36}
}

async function capture(page,preset){
  const {route,station,dir,view,light,weather,time,run}=preset
  const params=new URLSearchParams({route,station,dir})
  await page.routeWebSocket(/.*/,()=>{})
  await page.addInitScript(p=>localStorage.setItem('ts:prefs:v1',JSON.stringify(p)),
    {quality:'high',muted:true,light,weather,time})
  // Like check-day-night.mjs, expose the game only inside the capture tab.
  await page.route(/\/src\/game\.ts/,async r=>{
    const response=await r.fetch()
    const body=(await response.text()).replace('begin() {','begin() {window.readmeGame=this;')
    await r.fulfill({response,body})
  })
  await page.goto('http://127.0.0.1:'+Number(process.env.PORT||5287)+'/?'+params)
  assert.equal(await page.locator('#route').inputValue(),route)
  assert.equal((await page.locator('#station option:checked').innerText()).split('　')[1],station)
  assert.equal(await page.locator('#direction [aria-pressed=true]').getAttribute('data-dir'),String(dir))
  await page.locator('#s-vehicle img').evaluate(img=>img.decode())
  if(view==='diagram'||run){
    await page.click('#schedule')
    const trips=page.locator('.d-list button')
    if(run)await trips.filter({hasText:run}).click()
    else await trips.filter({hasText:station}).first().hover()
  }
  if(view!=='map'&&view!=='diagram'){
    await page.click('#drive')
    await page.waitForFunction(()=>window.readmeGame?.stage==='on')
    await page.evaluate(async ({offset,view,pose,fov,hud,station,dir,light,time})=>{
      const g=window.readmeGame,w=g.world,s=g.sim
      g.stage='pause'
      if(!hud)g.hud.toggle()
      if(offset){
        s.position=(offset<0?s.target:s.current).d+offset
        s.phase='driving'
        s.doors=0
      }
      w.switchTo(view)
      if(pose){
        // Keep the camera below the campus terrain for station interiors.
        w.flight.update=()=>{}
        const [x,y,z,yaw,pitch]=pose
        w.flight.position.set(x,y,z)
        Object.assign(w.flight,{yaw,pitch})
        w.fov=fov??0
      }
      if(hud){
        g.hud.view(view,w.car)
        g.hud.update(g.rate)
        if(view==='glide')g.hud.gliding(w.glide)
      }
      for(let i=0;i<5;i++){
        w.render()
        await new Promise(resolve=>setTimeout(resolve,180))
      }
      if(s.current.stop.name!==station||w.course.dir!==dir||w.mode!==view||
        (!time&&w.day!==light)||!w.renderer.info.render.calls||
        !w.camera.position.toArray().every(Number.isFinite))throw Error('Unexpected scene state')
    },preset)
    if(!preset.hud)await page.addStyleTag({content:'#hud-return{display:none!important}'})
  }
  await page.evaluate(()=>document.fonts.ready)
  return page.screenshot({type:'jpeg',quality:92})
}

const readme=await readFile(new URL('../../README.md',import.meta.url),'utf8')
const inline=new Set(Array.from(readme.matchAll(/!\[[^\]]*\]\(docs\/images\/seoul\/([\w-]+)\.jpg\)/g),m=>m[1]))
const supported=[...inline].filter(name=>Object.hasOwn(presets,name))
const args=process.argv.slice(2)
if(args.length===1&&args[0]==='--list'){
  console.log(`Supported (${supported.length}/${inline.size}):`,supported.join(' '))
  console.log('Unconfirmed:',[...inline].filter(name=>!supported.includes(name)).join(' '))
  process.exit(0)
}
const names=args.length?[...new Set(args.map(name=>name.replace(/\.jpg$/,'')))]:supported
for(const name of names)assert.ok(supported.includes(name),'No confirmed inline preset: '+name)
assert.ok(names.length,'No matching README images')
if(!args.length)console.warn(`Capturing ${names.length}/${inline.size} inline images; see --list for omissions.`)
const dest=process.env.CAPTURE_DIR||await mkdtemp(join(process.env.DELTA_SCRATCH_DIR||tmpdir(),'readme-web-'))
await mkdir(dest,{recursive:true})
console.log('Capture directory:',dest)
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
try{
  for(const name of names){
    const {width,height}=presets[name]
    const page=await browser.newPage({viewport:{width,height},locale:'ko-KR'})
    page.setDefaultTimeout(90000)
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    try{
      console.log(name)
      const jpeg=await capture(page,presets[name])
      assert.deepEqual(errors,[])
      await writeFile(join(dest,name+'.jpg'),jpeg,{flag:'wx'})
    }finally{await page.close()}
  }
}finally{await browser.close()}
