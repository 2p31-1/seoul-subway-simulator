// world.ts, weather.ts, flight.ts, person.ts, exterior.ts, adaptive.ts: 실제 노선 위에서 시점과 조명을 기록한다.
// 건물·역·차량을 싣지 않으므로 지면과 지붕은 land()의 간단한 식이다. Rust 시험도 같은 식을 쓴다.
import * as T from 'three'
import {RailWorld} from '../../../../src/scene/world.ts'
import {WeatherEffects,weatherOpening} from '../../../../src/scene/weather.ts'
import {Flight} from '../../../../src/scene/flight.ts'
import {Solids} from '../../../../src/scene/solids.ts'
import {exterior} from '../../../../src/scene/exterior.ts'
import {ResolutionPolicy} from '../../../../src/scene/adaptive.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {spans} from '../../../../src/scene/bridges.ts'
import {yeongjongSpan} from '../../../../src/scene/yeongjong.ts'
import {Wreck} from '../../../../src/scene/derailment.ts'
import {trip} from '../../fixture.mjs'
import {cabPosition} from '../../../../src/train/cab.ts'
import {environmentalStart} from '../../../../src/seoul/environment.ts'
import {defaults,prefs} from '../../../../src/ui.ts'

const ground=(x,z)=>Math.abs(x%3000)>2900?Infinity:Math.abs(z%3000)>2900?NaN:x*.013%7+z*.017%5+6
// 비행은 물 위를 지나고, 근평면은 강바닥에서 잰다.
const surface=(x,z)=>Math.max(ground(x,z),Math.abs(z%800)<250?14:-Infinity)
const roof=(x,z)=>Math.abs(x%90)<20&&Math.abs(z%70)<25?38:-Infinity
const around=()=>({ground:surface,open:(x,z)=>Math.abs(x%90)<20&&Math.abs(z%70)<25,solids:new Solids(),ready:()=>true,stamp:()=>0,shells:()=>[]})
// 0의 부호는 그림에 영향이 없어 +0으로 맞춘다.
const numbers=list=>Float64Array.from(list.flatMap(v=>typeof v==='number'?[v]:typeof v==='boolean'?[Number(v)]:v.toArray()),n=>n+0)
const each=(list,call)=>Float64Array.from(list.flatMap(v=>[...call(v)]))
const routes=[['K1','용산',1],['K1','용산',-1],['K2','강남',1],['K3','옥수',1],['K5','여의도',1],['K7','자양',1],['K7','자양',-1],
  ['K9','개화',1],['Ke','청라국제도시',1],['Ke','청라국제도시',-1],['K1G','광명',1],['K1G','광명',-1],['Kc','이촌',1],['Kf','가평',1],['K6','이태원',-1]]
const modes=['passenger','cab','window','exterior','front','drone','free','glide']
const incidents=[undefined,undefined,undefined,{cause:'overspeed',side:1,speed:96,limit:60,elapsed:1.1,duration:3.6,car:0},
  {cause:'collision',side:-1,speed:41,limit:60,elapsed:.7,duration:3.6,car:1},{cause:'buffer',side:1,speed:33,limit:60,elapsed:0,duration:3.6,car:0}]

async function stage(code,dir){
  const {course,input}=await trip(code,dir===1?0:-1,dir),f=course.line.train
  const scene=new T.Scene(),shadow=()=>new T.DirectionalLight(0xfff2d8,1.39)
  const w=Object.create(RailWorld.prototype)
  w.stale=[]
  scene.fog=new T.FogExp2(0x070c12,.012)
  Object.assign(w,{course,scene,camera:new T.PerspectiveCamera(65,16/9,.035,13000),
    gaze:new T.Vector2(),gazeTarget:new T.Vector2(),car:0,sitting:false,aimSide:1,rot:{x:0,y:0},desk:false,fov:0,eyeDistance:0,
    point:new T.Vector3(),focus:new T.Vector3(),sunTarget:new T.Vector3(),offset:0,seat:0,portals:[],mode:'cab',
    city:{ground,roof},flight:new Flight(course,around()),fog:scene.fog,
    ambient:new T.HemisphereLight(0xe1edff,0x887568,1.1),direct:shadow(),lamp:new T.SpotLight(0xfff4dd,240,147,.38,.64,1.23),
    fill:new T.SpotLight(0xe5ebff,78,46,.76,.86,1.48),dots:[0,1,2,3].map(()=>new T.PointLight(0xffedce,10,12,1.75)),
    bounce:new T.PointLight(0xd4edff,6,9,1.96),
    env:{texture:'hall'},daylightEnv:{texture:'day'},localEnv:{texture:'probe'},reflectionAt:-1,
    kit:{sky:'day',darkSky:'dark',has:()=>false},
    film:{colorSpace:'HDR',blendProbe(a,b,t,yaw){this.blend=[t,yaw];return 'probe'}},
    captureEnvironment(i){this.reflectionAt=i},
    train:{length:f.length,width:f.width,height:f.height,floor:f.floor,doors:f.doors,
      cars:Array.from({length:f.count},()=>new T.Group()),
      cab:cabPosition(f),passenger:new T.Vector3(-.038,f.floor+1.48,f.doors.at(-1)+.055),
      update(){},setInteriorCar(){},setLamps(){},setPower(){}}})
  Object.assign(w.direct.shadow.camera,{top:16,bottom:-16,left:-16,right:16,near:1,far:64})
  w.direct.shadow.bias=-.00027;w.direct.shadow.radius=4.2
  w.contacts=w.train.cars.map(()=>new T.Object3D())
  w.weather=new WeatherEffects(scene)
  for(const [i,[at,under]] of course.track.zones.entries()){
    if(i&&course.track.zones[i-1][1]!==under)w.portals.push({at,out:under?-1:1})
  }
  return {w,input:{...input,cab:w.train.cab}}
}

/** 시점 8개, 조작, 사고, 낮밤과 날씨를 난수로 섞는다. */
async function world(code,station,dir){
  const inputs=[],outputs=[]
  {
    const {w,input}=await stage(code,dir),c=w.course,r=random(code.charCodeAt(1)*97+dir)
    const middle=c.stations.find(s=>s.stop.name===station).d
    Object.assign(prefs,defaults,{quality:'high',mouseLook:true})
    for(let n=0;n<160;n++){
      const spread=n%3===0?c.length:n%3===1?1200:200
      const gate=n%5===4&&w.portals[Math.floor(r()*w.portals.length)]
      const position=Math.min(c.length,Math.max(0,gate?gate.at+(r()-.5)*260:middle+(r()-.5)*spread))
      const before=c.before(position),stopped=r()<.3
      const incident=incidents[Math.floor(r()*incidents.length)]
      const current=before,target=c.stations[before.index+1]
      const sim={course:c,position,speed:stopped?0:r()*28,accel:(r()-.5)*2,elapsed:r()*400,stopped,doors:stopped?r():0,current,target,
        progress:(position-current.d)/(target.d-current.d||1),headlight:r()<.7,foglight:r()<.3,
        derailment:incident&&{...incident,position:position-3}}
      w.sim=sim
      const after=n%4?0:r()*20
      const day=['day','dusk','night'][n%3],weather=['clear','cloudy','rain','snow','fog'][Math.floor(r()*5)]
      const aspect=[16/9,4/3,.46,1][n%4],shake=r()<.5,mode=incident&&n%8===3?['exterior','side','top'][Math.floor(r()*3)]:modes[n%8]
      Object.assign(prefs,{weather,shake})
      w.day=day;w.camera.aspect=aspect;w.camera.updateProjectionMatrix()
      w.switchTo(mode)
      const look=[(r()-.5)*400,(r()-.5)*300],zoom=(r()-.5)*900,walk=[(r()-.5)*9,(r()-.5)],mouse=[(r()-.5)*2,(r()-.5)*2],dt=r()*.1
      const head=[(r()-.5)*.2,(r()-.5)*.1],car=Math.floor(r()*c.line.train.count),sitting=r()<.5,choose=mode==='passenger'&&r()<.7
      const move=r()*.1-.05
      if(choose)w.passengerChoice(car,sitting);else w.car=0
      w.zoom(zoom);w.look(...look);w.walk(...walk);w.turnHead(...head);w.moveCab(move)
      w.followMouse(...mouse);w.trackMouse(dt)
      if(w.flying)w.flight.update(w.mode,position)
      w.wreck=undefined;w.outlook=undefined
      if(incident){
        w.wreck=new Wreck(c,sim.derailment,{ground,roof});w.after=after
        w.wrecked=w.effects={update(){}}
        w.lookOut()
      }
      w.locate();w.film.blend=undefined;w.lights()
      const u=name=>w.scene.getObjectByName(name),field=u('Precipitation'),glass=u('Window rain'),sky=u('Weather sky')
      const value=(o,...keys)=>keys.map(k=>o.material.uniforms[k].value)
      const lamp=l=>[l.color,l.intensity,l.position,...l.target?[l.target.position]:[],l.distance??0,l.angle??0]
      inputs.push({position,speed:sim.speed,accel:sim.accel,elapsed:sim.elapsed,stopped,doors:sim.doors,
        current:current.index,target:target.index,progress:sim.progress,headlight:sim.headlight,foglight:sim.foglight,
        incident:sim.derailment??null,after,day,weather,aspect,shake,mode,look,zoom,walk,mouse,dt,head,choose,car,sitting,move})
      outputs.push({
          eye:numbers([w.camera.position,w.camera.quaternion,w.camera.fov,w.camera.near,w.eyeDistance,w.audibility]),
          coaches:each(w.train.cars,o=>numbers([o.position,o.quaternion])),
          contacts:each(w.contacts,o=>numbers([o.position,o.quaternion])),
          ambient:w.ambient.intensity,
          sun:numbers([...lamp(w.direct).slice(0,4),w.direct.shadow.camera.top,w.direct.shadow.camera.far,w.direct.shadow.bias,w.direct.shadow.radius]),
          lamp:numbers(lamp(w.lamp)),fill:numbers(lamp(w.fill)),dots:each(w.dots,l=>numbers(lamp(l).slice(0,3))),bounce:numbers(lamp(w.bounce).slice(0,3)),
          fog:numbers([w.fog.color,w.fog.density]),
          backdrop:typeof w.scene.background==='string'?w.scene.background:'none',backdropIntensity:w.scene.backgroundIntensity,
          reflection:w.scene.environment,blend:w.film.blend?numbers([...w.film.blend,w.reflectionAt]):null,
          reflectionIntensity:w.scene.environmentIntensity,reflectionYaw:w.scene.environmentRotation.y+0,
          exposure:w.film.exposure,daylight:w.film.daylight,
          clouds:sky.visible?numbers(value(sky,'horizon','cover','textureStrength')):null,
          field:field.visible?numbers(value(field,'dropColor','snow','amount','speed','roofY','track','opening','platform','halfCoach','carCount','deck','carriageway','deckPlane')):null,
          particles:field.visible?field.geometry.instanceCount:0,
          shelters:field.visible?each(w.weather.coaches.slice(0,w.train.cars.length),v=>numbers([v])):null,
          ground:numbers([w.weather.groundCover.value]),
          beads:glass.visible?numbers([glass.position,glass.quaternion,...value(glass,'dimensions','amount')]):null
        })
      w.reflectionAt=-1
    }
    return {input:{...input,rows:inputs},output:outputs}
  }
}

/** 비행 시점의 연속 조작. 지면이 없는 곳과 지붕 위를 지난다. */
async function flight(code,station,dir){
  const {w:{course:c},input}=await stage(code,dir),r=random(code.charCodeAt(1)*31+dir)
  const start=c.stations.find(s=>s.stop.name===station).d,runs=[],output=[]
  for(const first of ['drone','free','glide']){
    let mode=first
    const f=new Flight(c,around()),camera=new T.PerspectiveCamera(),steps=[]
    f.reset(mode,start)
    for(let i=0;i<120;i++){
      const held=['forward','back','left','right','up','down','fast','crouch'].filter(()=>r()<.25)
      const dt=r()*.2,look=i%5?[0,0]:[(r()-.5)*120,(r()-.5)*90],zoom=i%9?0:(r()-.5)*400
      f.look(mode,...look);f.zoom(zoom);mode=f.move(mode,dt,k=>held.includes(k));f.update(mode,start+i)
      f.place(camera,mode)
      steps.push({held,dt,look,zoom})
      output.push(numbers([camera.position,camera.quaternion,f.distance,f.sky,f.person.speed,mode==='drone'?0:f.person.height,f.person.stuck,f.person.grounded,f.person.flying]))
    }
    runs.push({mode:first,steps})
  }
  return {input:{...input,start,runs},output}
}

async function lens(code,station,dir){
  const {w:{course:c},input}=await stage(code,dir),r=random(dir+41),rows=[],output=[]
  for(let i=0;i<400;i++){
    const row=[r()*c.length,r()*2-1,(r()-.5)*3,(r()-.5)*2,r()*.8],{d,x,height}=exterior(c,...row)
    rows.push(row);output.push(numbers([d,x,height]))
  }
  return {input:{...input,rows},output}
}

/** 터널 앞뒤의 강수 범위와 청담대교·영종대교의 지붕. 다리 양 끝 100 m 밖까지 잰다. */
/** 터널 앞뒤의 강수 범위와 청담대교·영종대교의 지붕. 다리 양 끝 100 m 밖까지 잰다. */
/** Rust 시험이 노선을 만드는 자료. */
export function lines(database){
  return [...routes,['K4','한대앞',1],['K9','개화',-1]].map(([code,station,dir])=>{
    const all=database[code].stops,{plan,tracks}=departure(database,code,dir===1?0:all.length-1,dir)
    return {code,dir,line:plan.line,tracks:tracks[plan.line.code],cab:cabPosition(plan.line.train).toArray()}
  })
}

async function cover(code,station,dir){
  const {w,input}=await stage(code,dir),c=w.course,at=[],along=[],decks=[]
  for(const [d] of c.track.zones)for(let x=-44;x<=44;x++)at.push(d+x)
  const span=code==='Ke'?yeongjongSpan(c):code==='K7'?spans(c)[0]:undefined
  if(span){
    w.mode='free';w.sim={course:c,speed:0,elapsed:0,doors:0}
    for(let d=span.a-110;d<span.b+110;d+=3.7){
      w.weather.update({camera:w.camera,train:w.train,sim:w.sim,mode:'free',weather:'rain',day:'day',ambient:w.ambient,direct:w.direct,
        fog:w.fog,outside:1,station:0,eyeDistance:d})
      const u=w.weather.field.material.uniforms
      along.push(d);decks.push(numbers([u.deck.value,u.carriageway.value,u.deckPlane.value]))
    }
  }
  return {input:{...input,at,along},output:{openings:at.map(d=>numbers(weatherOpening(c,d))),decks}}
}

function resolution(){
  const r=random(5),p=new ResolutionPolicy(),input=[],output=[]
  let now=0
  for(let i=0;i<60000;i++){
    const base=[16.7,24,34,45,9][Math.floor(i/700)%5]
    now+=r()<.001?400:base*(.8+.4*r())
    input.push(now);output.push(+p.sample(now),p.scale)
  }
  return {input:Float64Array.from(input),output:Float64Array.from(output)}
}

/** 움직이는 동안 생기고 사라지는 선로 칸과 역. 실제로 짓지는 않고 advance가 찾는 번호만 적는다. */
async function stream(code,station,dir){
  const stop=()=>{throw 'stop'},trap=new Proxy({},{get:stop,ownKeys:stop})
  const {w,input}=await stage(code,dir),c=w.course,r=random(dir+7),steps=[],output=[]
  {
    const track=new Set(),stations=new Map(),sorted=list=>numbers([...list].sort((a,b)=>a-b))
    let asked,dropped,added,gone,made,d=c.stations.find(s=>s.stop.name===station).d
    // updateDay는 매번 재질 묶음을 들여다보므로 비워 둔다. 두면 역을 지으려는 것으로 잘못 안다.
    Object.assign(w,{core:-999,updateDay(){},loaded:true,rivers:{update(){}},net:trap,kit:trap,
      city:{ground,update(...a){w.extentSeen=a[4]}},
      track:{*[Symbol.iterator](){for(const i of [...track])yield [i,{dispose(){}}]},values:()=>[],
        has(i){if(!track.has(i)){track.add(i);added.push(i)}return true},
        delete(i){track.delete(i);dropped.push(i)}},
      stations:{*[Symbol.iterator](){for(const e of [...stations])yield e},values:()=>[],
        has(i){asked=i;return stations.has(i)},delete(i){stations.delete(i);gone.push(i)}}})
    for(let i=0;i<160;i++){
      d=Math.min(c.length,Math.max(0,d+(r()-.4)*(i%40===0?4000:i%3?150:700)))
      const flying=i%50>35
      dropped=[];added=[];gone=[];made=[]
      w.mode=flying?'drone':'cab'
      w.sim={course:c,position:d,elapsed:0,environmentStart:0,stopped:true,current:c.stations[0],target:c.stations[1]}
      if(i%50===0||i%50===36)w.core=-999
      for(;;){
        try{w.advance();break}
        catch(e){
          // 역을 지으려는 순간 멈춘다. 지은 것으로 하고 같은 자리를 다시 본다.
          if(e!=='stop')throw e
          stations.set(asked,{st:c.stations[asked],dispose(){}});made.push(asked);w.core=-999
        }
      }
      steps.push({at:flying?w.flight.distance:d,flying,refresh:i%50===0||i%50===36})
      output.push({dropped:sorted(dropped),added:sorted(added),gone:sorted(gone),made:sorted(made),extent:numbers(w.extentSeen)})
    }
  }
  return {input:{...input,steps},output}
}

function starts(){
  const input=[],output=[]
  for(const time of ['','00:00','07:45','23:59','24:00'])for(const light of ['real','day','dusk','night'])
    for(const elapsed of [0,12.75,3600])for(const now of [1774000000123,1797609600000,1797606000000.5])for(const service of [null,27930]){
      input.push({time,light,elapsed,now,service})
      output.push(environmentalStart({time,light},elapsed,now,service??undefined))
    }
  return {input,output}
}

const along=(name,call,list)=>list.map(([code,station,dir])=>[[name,code,station,dir].join(' '),()=>call(code,station,dir)])
export default {...Object.fromEntries([
  ...along('world',world,routes),...along('flight',flight,routes.slice(0,9)),...along('lens',lens,routes),...along('cover',cover,routes),
  ...along('stream',stream,[...routes,['K4','한대앞',1],['K9','개화',-1]])]),resolution,starts}
