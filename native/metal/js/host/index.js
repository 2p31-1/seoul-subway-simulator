// 장면 호스트의 진입점. Rust, Node 덤프, 브라우저 덤프가 globalThis.host로 부른다.
import {tick,report,errors} from './dom.js'
import * as T from 'three'
import {tally,Packer} from './pack.js'
import {trips} from './trip.js'
import {departure,seoulNetwork,boardable} from '../../../../src/seoul/network.ts'
import {environmentalStart} from '../../../../src/seoul/environment.ts'
import {Course} from '../../../../src/course.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {RailWorld} from '../../../../src/scene/world.ts'
import {prefs} from '../../../../src/ui.ts'

let database,world,sim,net
const host=globalThis.host={T,prefs,errors,tick,ready:false,busy:false,error:null,message:'',
  get world(){return world},get sim(){return sim},get packer(){return world?.renderer.packer}}

/** 부르는 쪽은 ready 또는 error를 확인한다. 반환하는 약속은 시험에서만 쓴다. */
host.open=async pose=>{
  host.ready=false;host.error=null;host.busy=true
  try{
    host.close()
    database??=await (await fetch('./data/seoul.json')).json()
    net??=seoulNetwork(database)
    const p=resolve(pose)
    if(p.now!==undefined)Date.now=()=>p.now
    Object.assign(prefs,{quality:'high',light:'real',time:p.time,weather:p.weather,shake:false,assist:false,
      terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false},p.prefs)
    const {plan,tracks}=departure(database,p.route,p.from.index,p.dir,undefined,p.vehicle??'312025')
    sim=new Simulation(new Course(plan.line,plan.dir,tracks),plan,'drive')
    sim.environmentStart=environmentalStart(prefs,0,Date.now())
    sim.driverAssist=prefs.assist
    const [width,height]=p.size
    const canvas={clientWidth:width,clientHeight:height,style:{},addEventListener(){},setPointerCapture(){}}
    world=new RailWorld(canvas,sim,net,'cab',{vehicles:[],now:0})
    attach(world)
    await world.open(m=>{host.message=m})
    arrange(p)
    // 열차를 옮긴 뒤에는 CCTV 네 칸을 한꺼번에 다시 그린다. 한 칸씩 갱신하면 묶음에
    // 옛 위치의 카메라가 남아 차 밖이 찍힌다.
    if(world.saloonMonitor)Object.assign(world.saloonMonitor,{tile:0,last:-Infinity})
    host.pose=p;host.ready=true
  }catch(e){host.error=e?.stack?String(e)+'\n'+e.stack:String(e);report(e)}
  host.busy=false
}
/** 다른 쪽(js/game)이 만든 RailWorld를 묶는다. 이때 시간과 입력은 그쪽이 진행하고 take()만 부른다.
 * open()보다 먼저 불러야 첫 묶음이 전체 장면을 담는다. */
host.adopt=(nextWorld,nextSim=nextWorld.sim)=>{
  world=nextWorld;sim=nextSim;attach(world);host.ready=true
  return world
}
/** 이 묶음의 RailWorld. 렌더러 대역이 이미 끼워져 있다. */
host.RailWorld=RailWorld
host.close=()=>{world?.dispose();world=undefined;sim=undefined;host.ready=false}

/** 한 프레임을 갱신하고 묶음을 돌려준다. */
host.frame=(dt=0,now=performance.now())=>{
  if(dt>0)sim.step(dt)
  world.render(now)
  return host.take()
}
host.render=(now=performance.now())=>world.render(now)
/** 이식한 Rust 코드가 대신 그릴 부분. 웹 코드는 그대로 돌지만 그 물체는 묶음의 모든 패스에서 빠지고,
 * 묶음의 native에 무엇이 있어야 하는지가 실린다. 바꾼 뒤 resync하면 받는 쪽도 처음부터 맞춘다. */
host.replace=names=>{
  for(const name of names)if(!parts[name])throw Error('교체할 수 없는 부분 '+name)
  replaced=new Set(names);tripSent=undefined
}
const parts={
  track:w=>[...w.track.values()].map(b=>b.group),
  stations:w=>[...w.stations.values()].map(s=>s.group),
  train:w=>[...w.train?.cars??[],...w.contacts]
}
let replaced=new Set(),tripSent
const skip=w=>new Set([...replaced].flatMap(name=>parts[name](w)))
function nativePart(w,full){
  if(!replaced.size)return null
  const s=w.sim,trip=trips.get(s.plan),fresh=full||tripSent!==trip
  if(!trip||trip.booking?.run<0)throw Error('노선을 만든 인자를 알 수 없음')
  tripSent=trip
  return {modules:[...replaced],track:[...w.track.keys()],stations:[...w.stations.values()].filter(s=>!s.pending).map(s=>s.st.index),
    signal:{position:s.position,elapsed:s.elapsed,serviceTime:s.serviceTime,last:s.final.index,current:s.current.index,stopped:s.stopped,
      closed:s.phase==='closed',departureTime:s.departureTime??null},
    trip:fresh?trip:null}
}
host.take=()=>{
  const w=world,k=w.renderer.packer
  k.frame={exposure:w.film.exposure,daylight:w.film.daylight,high:prefs.quality!=='low',size:w.renderer.size,mode:w.mode,light:w.day,
    weather:prefs.weather,quality:prefs.quality,elapsed:sim.elapsed,clock:sim.environmentStart+sim.elapsed*1000}
  k.state={route:sim.course.line.code,dir:sim.course.dir,position:sim.position,speed:sim.speed,accel:sim.accel,notch:sim.notch,reverser:sim.reverser,
    phase:sim.phase,doors:sim.doors,left:sim.left,right:sim.right,station:sim.current.stop.name,next:sim.target.stop.name,
    distance:sim.target.d-sim.position,limit:sim.lineSpeed,tunnel:sim.course.tunnel(sim.position)}
  k.native=nativePart(w,k.seq===0)
  // 앞 장면과 이 장면을 만들며 나온 임시 값을 장면마다 한 번 치운다.
  if(w.renderer.fresh){w.renderer.fresh=false;globalThis.native?.garbage?.()}
  return k.take()
}
/** 받는 쪽이 처음부터 다시 시작할 때 부른다. 새 전체 묶음을 돌려주고 이후 변경분도 이 묶음을 기준으로 한다.
 * 한 번만 찍는 역 반사 프로브와 갱신을 거르는 강 반사·CCTV도 다시 그린다. */
host.resync=(now=performance.now())=>{
  const {renderer}=world,old=renderer.packer
  renderer.packer=successor(old);old.release()
  world.reflectionAt=-1;world.rivers.mirroredAt=-Infinity
  if(world.saloonMonitor)Object.assign(world.saloonMonitor,{tile:0,last:-Infinity})
  world.render(now)
  return host.take()
}
const successor=old=>Object.assign(new Packer(old.renderer),{probeOf:old.probeOf,probeSerial:old.probeSerial,images:old.images,
  imageSerial:old.imageSerial,programs:old.programs})
/** 시험용. 본 화면만 담은 전체 묶음이며 원래의 변경분 흐름에는 영향이 없다. 프로브 패스는 들어 있지 않다. */
host.snapshot=()=>{
  const {renderer}=world,old=renderer.packer,fresh=successor(old)
  renderer.packer=fresh
  try{world.film.render(world.scene,world.camera);return host.take()}
  finally{old.imageSerial=fresh.imageSerial;renderer.packer=old;fresh.release()}
}
host.pending=()=>[...world.stations.values()].some(s=>s.pending)
host.tally=()=>({...tally(world.scene),...counts()})
function counts(){
  let objects=0;world.scene.traverse(()=>objects++)
  return {objects,stations:world.stations.size,track:world.track.size}
}

// Film의 패스 구성은 정해져 있어 렌더러가 직접 실행한다. 여기서는 본 화면과 입력값만 넘긴다.
function attach(w){
  const {film,renderer}=w
  film.render=(scene,camera)=>{renderer.setRenderTarget(null);renderer.render(scene,camera)}
  film.prepare=async()=>{}
  renderer.skip=()=>skip(w)
  // 다음 장면을 만드는 동안 끝난 장면을 쥐고 있지 않는다.
  renderer.disposed=()=>{if(world===w){world=undefined;sim=undefined;host.ready=false}}
  renderer.fresh=true
  const blend=new T.Texture()
  blend.isPMREMTexture=true
  film.blendProbe=(base,station,weight,yaw=0)=>{
    if(weight<=0)return base.texture
    if(weight>=1)return station.texture
    const old=renderer.packer.probeOf.get(blend)
    renderer.packer.probeOf.set(blend,{id:old?.id,kind:'blend',base:base.texture,station:station.texture,weight,yaw})
    return blend
  }
}

// 비교 포즈의 출발역을 정한다(scripts/parity/poses.mjs와 같은 규칙).
function resolve(raw){
  const p={dir:1,offset:0,view:'cab',yaw:0,pitch:0,time:'12:00',weather:'clear',speed:0,notch:0,doors:false,
    headlight:true,foglight:false,size:[1440,810],elapsed:3,...raw}
  if(p.date)p.now??=Date.parse(p.date+'T12:00:00+09:00')
  if(p.from)return p
  const stops=net[p.route].stops,last=p.route==='K2'?stops.length-1:stops.length
  const at=typeof p.station==='number'?p.station:stops.findIndex(s=>(s.name===p.station||s.code===p.station)&&boardable(p.route,s.name))
  if(!stops[at])throw Error('역 없음 '+p.route+' '+p.station)
  const wrap=i=>p.route==='K2'?(i+last)%last:i
  let from=at
  if(p.offset<-1.25||p.route==='K2'||at===(p.dir===1?stops.length-1:0)){
    do from=wrap(from-p.dir);while(stops[from]&&!boardable(p.route,stops[from].name))
    if(!stops[from])throw Error('출발역 없음')
  }
  return {...p,from:{index:from},code:stops[at].code,station:stops[at].name}
}

// scripts/parity/web.mjs의 arrange와 같은 배치. 적분 없이 열차와 카메라를 놓는다.
function arrange(p){
  const s=sim,w=world,c=s.course
  const marker=c.stations.find(v=>v.stop.code===p.code&&v.d>=s.current.d-.1)??c.stations.find(v=>v.stop.name===p.station)
  s.position=Math.min(c.length,Math.max(0,marker.d+p.offset))
  s.elapsed=p.elapsed
  s.environmentStart-=p.elapsed*1000
  s.speed=p.speed/3.6;s.accel=0;s.notch=p.notch;s.buzzer=0;s.stage=1
  s.headlight=p.headlight;s.foglight=p.foglight
  const calls=s.calls,here=calls.findLast(v=>v.d<=s.position+1.25)??calls[0]
  s.current=here
  s.target=calls.find(v=>v.index>here.index)??s.final
  const stopped=!p.speed&&Math.abs(here.d-s.position)<=1.25
  s.phase=stopped?(p.doors?'open':'closed'):'driving'
  s.doors=stopped&&p.doors?1:0
  s.changeover?.update(s.position,true)
  s.updateBrakes(0)
  w.switchTo(p.view)
  w.releaseMouse()
  const rad=Math.PI/180,f=w.flight
  if(p.view==='drone'){
    f.yaw-=p.yaw*rad
    if(p.orbit){f.radius=p.orbit.radius??f.radius;f.height=p.orbit.height??f.height}
  }else if(p.view==='free'){
    if(p.world){
      const [x,y,z,tx,ty,tz]=p.world,flat=Math.hypot(tx-x,tz-z)
      let best=Infinity
      for(let d=0;d<=c.length;d+=8){
        const q=c.frame(d),r=Math.hypot(q.x-x,q.z-z)
        if(r<best){best=r;f.distance=d}
      }
      f.position.set(x,y,z);f.yaw=Math.atan2(x-tx,z-tz);f.pitch=Math.atan2(ty-y,flat)
      // 자유 시점은 지면 위로 제한된다. 고정 시점은 지하역 안에도 서야 하므로 제한을 끈다.
      f.update('free',s.position);f.position.set(x,y,z);f.update=()=>{}
    }else if(p.spot){
      const [along,right,up]=p.spot
      f.distance=s.position+along
      const at=c.place(f.distance,right,up),yaw=c.frame(f.distance).yaw
      f.position.set(at.x,at.y,at.z);f.yaw=yaw;f.pitch=0
    }
    f.yaw-=p.yaw*rad;f.pitch+=p.pitch*rad
  }else if(p.view==='glide'){
    f.glide.yaw-=p.yaw*rad;f.glide.heading=f.glide.yaw;f.glide.pitch+=p.pitch*rad;f.glide.path=f.glide.pitch
  }else{
    w.rot.x=-p.yaw*rad;w.rot.y=p.pitch*rad
  }
  w.core=-999
  if(p.fov)w.fov=p.fov-w.baseFov()
}
