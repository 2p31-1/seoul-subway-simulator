// Reproduce poses in the shipped WebGL build. The bundle on disk is left
// alone. The browser receives a copy whose begin() hands us the game object
// instead of starting the frame loop, so no wall-clock time enters the scene.
import assert from 'node:assert/strict'
import {chromium} from 'playwright'

export async function openBrowser(...more){
  return chromium.launch({
    ...(process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}),
    headless:true,
    args:['--mute-audio','--use-angle='+(process.env.ANGLE||'metal'),'--force-color-profile=srgb','--hide-scrollbars',
      '--disable-background-timer-throttling','--ignore-gpu-blocklist','--enable-unsafe-swiftshader',...more]
  })
}

const launch='window.__parity=this;this.stage="pause";this.hud.update(this.rate);this.host.branch?.(this.sim);window.__parityReady=true;return;'

export async function captureWeb(browser,pose,file,base){
  const [width,height]=pose.size
  const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:1,locale:'ko-KR',
    timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage()
  page.setDefaultTimeout(120000)
  const errors=[]
  let active=0,lastNetwork=Date.now()
  const track=step=>()=>{active+=step;lastNetwork=Date.now()}
  page.on('request',track(1));page.on('requestfinished',track(-1));page.on('requestfailed',track(-1))
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,300))})
  let patched=false
  try{
    await page.routeWebSocket(/.*/,()=>{})
    await page.route(/\/(assets\/game-[^/]*\.js|src\/game\.ts)(\?|$)/,async route=>{
      const response=await route.fetch()
      const body=(await response.text()).replace(/(^|[^\w.$])begin\(\)\s*\{/,(m)=>{patched=true;return m+launch})
      await route.fulfill({response,body})
    })
    // Pin the calendar. Course of the sun, timetables and the river bus all
    // derive from it. performance.now() keeps running for throttles.
    await page.addInitScript(({now,prefs})=>{
      Date.now=()=>now
      const RealDate=Date
      window.Date=class extends RealDate{constructor(...a){if(a.length)super(...a);else super(now)}}
      window.Date.now=()=>now
      let seed=1
      Math.random=()=>{seed=(seed*16807)%2147483647;return seed/2147483647}
      localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs))
    },{now:Date.parse(pose.date+'T12:00:00+09:00'),prefs:{muted:true,quality:'high',light:'real',time:pose.time,weather:pose.weather,
      shake:false,assist:false,terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false,...pose.prefs}})
    await page.goto(base+'/?'+new URLSearchParams({route:pose.route,station:pose.from.name,dir:String(pose.dir),...(pose.vehicle&&{vehicle:pose.vehicle})}))
    await page.waitForSelector('#drive')
    await page.evaluate(()=>document.fonts.ready)
    const quiet=async(ms=400,limit=45000)=>{
      const end=Date.now()+limit
      while(active>0||Date.now()-lastNetwork<ms){
        if(Date.now()>end)return false
        await page.waitForTimeout(50)
      }
      return true
    }
    // Duplicate names and the Line 6 loop are ambiguous in the query string.
    await page.selectOption('#station',String(pose.from.index))
    const direction=page.locator(`#direction [data-dir="${pose.dir}"]`)
    assert.equal(await direction.isEnabled(),true,'direction unavailable')
    if(await direction.getAttribute('aria-pressed')!=='true')await direction.click()
    if(pose.service){
      await page.click('#schedule')
      await page.fill('#sheet input[type=time]',pose.service)
      // The list starts over for the new time.
      await page.waitForFunction(t=>document.querySelector('#sheet .d-list button time')?.textContent>=t,pose.service)
      await page.click('#sheet .d-list button')
      await page.waitForSelector('#schedule.booked')
    }
    const outside={select:'',search:'#find',settings:'#options',help:'#guide',schedule:'#schedule'}
    let state
    if(pose.screen in outside){
      if(outside[pose.screen])await page.click(outside[pose.screen])
      await quiet();await page.waitForTimeout(350)
      state={screen:pose.screen}
    }else{
      await page.click('#drive')
      await page.waitForFunction(()=>window.__parityReady||!document.querySelector('#toast')?.hidden)
      assert.ok(await page.evaluate(()=>window.__parityReady),'start failed '+errors.join(' / '))
      state=await page.evaluate(arrange,pose)
      const settle=async()=>{
        let settled=0,previous=''
        const stop=Date.now()+90000
        while(settled<3){
          assert.ok(Date.now()<stop,'scene did not settle')
          await quiet(250)
          const now=await page.evaluate(draw)
          settled=now.key===previous&&!now.pending?settled+1:0
          previous=now.key
          Object.assign(state,now.info)
          await page.waitForTimeout(160)
        }
      }
      await settle()
      if(pose.then){
        await page.evaluate(change,pose.then)
        await settle()
      }
      if(pose.screen)await page.evaluate(s=>{
        const g=window.__parity
        g.stage='on'
        g.action({pause:'pause',stops:'line',chart:'chart'}[s])
      },pose.screen)
      await page.evaluate(()=>{
        document.querySelector('#toast').hidden=true
        return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))
      })
      if(!pose.hud&&!pose.screen)await page.addStyleTag({content:'#hud-return,#incident-tools{visibility:hidden!important}'})
      // The pointer still rests where '#drive' was clicked, and the chart's
      // own drive button sits there; move it off so no hover colour shows.
      if(pose.screen){await page.mouse.move(0,0);await page.waitForTimeout(500)}
    }
    assert.ok(pose.screen in outside||patched,'game bundle hook not found')
    await page.screenshot({path:file,type:'jpeg',quality:95,animations:'disabled'})
    return {...state,errors}
  }finally{await context.close()}
}

// Runs in the page. Place the simulation and the camera without a step of
// integration. Angles in the pose are degrees, positive right and up.
function arrange(p){
  const g=window.__parity,s=g.sim,w=g.world,c=s.course
  const marker=c.stations.find(v=>v.stop.code===p.code&&v.d>=s.current.d-.1)??c.stations.find(v=>v.stop.name===p.station)
  s.position=Math.min(c.length,Math.max(0,marker.d+p.offset))
  s.elapsed=p.elapsed
  s.environmentStart-=p.elapsed*1000
  s.speed=p.speed/3.6;s.accel=0;s.notch=p.notch;s.buzzer=0;s.stage=1
  s.headlight=p.headlight;s.foglight=p.foglight
  const calls=s.calls
  const here=calls.findLast(v=>v.d<=s.position+1.25)??calls[0]
  s.current=here
  s.target=calls.find(v=>v.index>here.index)??s.final
  const stopped=!p.speed&&Math.abs(here.d-s.position)<=1.25
  s.phase=stopped?(p.doors?'open':'closed'):'driving'
  s.doors=stopped&&p.doors?1:0
  s.changeover?.update(s.position,true)
  s.updateBrakes(0)
  g.view(p.view)
  w.releaseMouse()
  const rad=Math.PI/180,f=w.flight,person=f.person??f
  f.unsettled=false
  if(p.view==='drone'){
    f.yaw-=p.yaw*rad
    if(p.orbit){f.radius=p.orbit.radius??f.radius;f.height=p.orbit.height??f.height}
  }else if(p.view==='free'){
    if(p.world){
      // Eye and target in world metres. Stream the track nearest to the eye.
      const [x,y,z,tx,ty,tz]=p.world,flat=Math.hypot(tx-x,tz-z)
      let best=Infinity
      for(let d=0;d<=c.length;d+=8){
        const q=c.frame(d),r=Math.hypot(q.x-x,q.z-z)
        if(r<best){best=r;f.distance=d}
      }
      f.position.set(x,y,z);person.yaw=Math.atan2(x-tx,z-tz);person.pitch=Math.atan2(ty-y,flat)
      // The free view keeps above the terrain. A fixed eye may stand in a
      // station below it, so take the streaming state and skip the limit.
      f.update('free',s.position);f.position.set(x,y,z);f.update=()=>{}
    }else if(p.spot){
      // along, right and up in metres from the pose point on the rail level.
      const [along,right,up]=p.spot
      f.distance=s.position+along
      const at=c.place(f.distance,right,up),yaw=c.frame(f.distance).yaw
      f.position.set(at.x,at.y,at.z);person.yaw=yaw;person.pitch=0
    }
    person.yaw-=p.yaw*rad;person.pitch+=p.pitch*rad
    // On foot from there, should the keys move the eye.
    f.person?.place(person.yaw,person.pitch,false)
  }else if(p.view==='glide'){
    const air=f.person??f.glide
    air.yaw-=p.yaw*rad;air.heading=air.yaw;air.pitch+=p.pitch*rad;air.path=air.pitch
  }else{
    w.rot.x=-p.yaw*rad;w.rot.y=p.pitch*rad
  }
  w.core=-999
  if(p.fov)w.fov=p.fov-w.baseFov()
  if(p.derail){
    // From the pose on: the cause, the seconds since then and since the end.
    const {cause='overspeed',car=0,side=1,t,after=0}=p.derail
    s.phase='driving';s.doors=0;s.ato=false
    s.derail(cause,car,side)
    for(const end=t;s.derailment.elapsed<end&&s.phase!=='end';)s.step(Math.min(1/60,end-s.derailment.elapsed+1e-9))
    g.view(p.view)
    w.rot.x=-p.yaw*rad;w.rot.y=p.pitch*rad
    // Every damaged car is made before the picture is taken.
    for(let i=0;i<20;i++)w.render(undefined,after)
    const render=w.render.bind(w)
    w.render=now=>render(now,after)
    if(s.phase==='end'){g.stage='finish';if(p.hud)g.hud.pause(true)}
    g.hud.incident(s.phase==='end')
  }
  if(p.hud===g.hud.hidden)g.hud.toggle()
  g.hud.update(1)
  return {...(p.derail&&{derail:{duration:s.derailment.duration,broken:w.wreck.broken,places:w.emergency?.places.map(q=>[q.kind,q.x-w.place.x,q.y-w.place.y,q.z-w.place.z].map(v=>v.toFixed?.(1)??v).join(' ')),
    impacts:s.derailment.impacts.length}}),marker:marker.d,position:s.position,station:s.current.stop.name,next:s.target.stop.name,tunnel:c.tunnel(s.position)}
}

// Runs in the page. Work the settings dialog while the trip is under way.
function change(to){
  const g=window.__parity
  // While paused every change would bring up the pause menu.
  g.stage='on'
  g.host.settings()
  const sheet=document.querySelector('#sheet'),find=s=>sheet.querySelector(s)
  for(const [key,value] of Object.entries(to)){
    if(key==='weather')find(`[data-weather=${value}]`).click()
    else{
      const input=find(key==='time'?'#scene-time':'#'+key)
      if(typeof value==='boolean')input.checked=value;else input.value=value
      input.onchange()
    }
  }
  find('#env-done').click()
  g.stage='pause'
}

function draw(){
  const g=window.__parity,w=g.world
  w.render();g.hud.update(1)
  const canvas=document.createElement('canvas');canvas.width=96;canvas.height=54
  const x=canvas.getContext('2d',{willReadFrequently:true})
  x.drawImage(w.renderer.domElement,0,0,96,54)
  let hash=0
  for(const v of x.getImageData(0,0,96,54).data)hash=(Math.imul(hash,31)+v)|0
  const {camera,renderer}=w,e=camera.matrixWorld.elements
  const pending=[...w.stations.values()].some(s=>s.pending)
  const gl=renderer.getContext(),info=gl.getExtension('WEBGL_debug_renderer_info')
  const {triangles,calls}=renderer.info.render
  return {key:[hash,triangles,calls,w.stations.size,w.track.size].join('/'),pending,info:{
    camera:{eye:[e[12],e[13],e[14]],forward:[-e[8],-e[9],-e[10]],up:[e[4],e[5],e[6]],
      fov:camera.fov,near:camera.near,far:camera.far,aspect:camera.aspect},
    speed:g.sim.speed*3.6,light:w.day,triangles,calls,draw:[renderer.domElement.width,renderer.domElement.height],
    gpu:info?gl.getParameter(info.UNMASKED_RENDERER_WEBGL):''}}
}
