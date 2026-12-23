import {crewLimits} from '../train/crew-window.ts'
import {openEnd} from '../train/automated.ts'
import {riverSurface} from './riverside.ts'
import {updateGyeongwonCrossings} from './gyeongwon-river.ts'
import * as T from 'three'
import {updateStreetWalkers,disposeStreetWalkers} from './street-walkers.ts'
import {Passengers} from './passengers.ts'
import {passengerSeat} from '../train/saloon-profile.ts'
import {updateWayside} from './wayside.ts'
import {WeatherEffects} from './weather.ts'
import {Dispatch} from '../seoul/dispatch.ts'
import {type Course} from '../course.ts'
import type {CameraType} from '../game.ts'
import {clamp, mix, smoothstep, type Network, type Vehicle} from '../lines.ts'
import type {Simulation} from '../simulation.ts'
import {makeTrain,preloadTrainAds,type Train} from '../train/index.ts'
import {prefs} from '../ui.ts'
import {tr} from '../i18n.ts'
import {Surfaces,lightingMode,type LightMode} from './materials.ts'
import {PI,type Batch} from './geometry.ts'
import {flatten,gapAt,isTube,trackSection,type Gap} from './way.ts'
import {SaloonMonitor} from '../train/cctv.ts'
import {Station} from './station.ts'
import {bufferSite} from './buffer-stop.ts'
import {Wreck,battery,heard,mains,trampled,type Surroundings} from './derailment.ts'
import {WreckedTrain} from './wreck-train.ts'
import {WreckEffects} from './wreck-effects.ts'
import {sceneAngle,wreckEye,type WreckEye,type WreckMode} from './wreck-view.ts'
import {Emergency,responders} from './emergency.ts'
import {trainContact} from './train-contact.ts'
import {exterior} from './exterior.ts'
import {Film} from './post.ts'
import {ResolutionPolicy} from './adaptive.ts'
import {Skyline} from './cityscape.ts'
import {Traffic,freeTimetable} from './traffic.ts'
import {IntercityTraffic} from './intercity.ts'
import {airportLight} from './airport-stations.ts'
import {gwangmyeongLayout} from './gwangmyeong.ts'
import {Flight,type FlightMode} from './flight.ts'
import {Solids,type Shell} from './solids.ts'
import {shells} from './shells.ts'
import {Passages} from './passages.ts'
import {alongHall,stationHall,withinHall} from './concourse.ts'
import {RiverBus} from './riverbus.ts'
import {Rivers} from './rivers.ts'

const worldUp=new T.Vector3(0,1,0)
const len=60
function airborneView(mode:CameraType):mode is FlightMode{return mode==='free'||mode==='drone'||mode==='glide'}
const viewSettings={passenger:65,cab:68,window:61,exterior:53,front:67,drone:57,free:66,glide:66,side:58,top:60,scene:52}
const outside=(mode:CameraType):mode is WreckMode=>mode==='exterior'||mode==='side'||mode==='top'||mode==='scene'
const paleFloor=new T.Color(0xa8a7a3)
const skyBlue=new T.Color(0x91b2ca),night=new T.Color(0x17283c),dusk=new T.Color(0xb38f88)
const dark=new T.Color(0x060910),inside=new T.Color(0x101a23)
const sunlit=new T.Color(0xfff4e5),sunset=new T.Color(0xffc8a0),moonlit=new T.Color(0x94b6ef)
export class RailWorld {
  renderer:T.WebGLRenderer
  film:Film
  scene=new T.Scene()
  camera=new T.PerspectiveCamera(65,16/9,.035,2410)
  train!:Train
  net:Network
  mode:CameraType
  sim:Simulation
  kit=new Surfaces()
  course:Course
  private passengers?:Passengers
  private weather?:WeatherEffects
  private dispatch?:Dispatch
  private stations=new Map<number,Station>()
  private track=new Map<number,Batch>()
  private core=-999
  private riverBus?:RiverBus
  private extent:[number,number]=[0,0]
  private city:Skyline
  private rivers:Rivers
  private flight:Flight
  get person(){return this.flight.person}
  private passages:Passages
  private gaze=new T.Vector2()
  private gazeTarget=new T.Vector2()
  followMouse(x:number,y:number){
    // Ease in near the centre so small pointer movements leave the line visible.
    const curve=(v:number)=>Math.sign(v)*Math.pow(clamp((Math.abs(v)-.055)/.945,0,1),1.35)
    this.gazeTarget.set(curve(x),curve(y))
  }
  releaseMouse(){
    this.gazeTarget.set(0,0)
    this.gaze.set(0,0)
  }
  trackMouse(dt:number){
    if(!prefs.mouseLook||this.desk||this.sim.derailment){this.releaseMouse();return}
    const {x,y}=this.gaze
    this.gaze.lerp(this.gazeTarget,1-Math.exp(-12*dt))
    if(this.mode==='glide'||this.mode==='free')this.flight.look(this.mode,this.gaze.x*230*dt,this.gaze.y*150*dt)
    else if(airborneView(this.mode))this.flight.look(this.mode,(this.gaze.x-x)*185,(this.gaze.y-y)*105)
  }
  get flying(){return airborneView(this.mode)}
  get audioMode(){
    const {mode}=this
    return airborneView(mode)||mode==='side'||mode==='top'||mode==='scene'?'exterior':mode
  }
  get audibility(){
    if(!this.flying)return 1
    let nearest=Infinity
    for(const car of this.train.cars)nearest=Math.min(nearest,this.camera.position.distanceToSquared(car.position))
    return Math.min(1,25/Math.sqrt(nearest+1))
  }
  moveFlight(dt:number,held:(key:string)=>boolean){
    if(!airborneView(this.mode))return
    this.mode=this.flight.move(this.mode,dt,held)
    if(this.mode==='drone')return
    const to=this.passages.through(this.person,i=>!!this.stations.get(i)&&!this.stations.get(i)!.pending)
    if(!to)return
    this.flight.arrive(to)
    this.mode='free'
    this.core=-999
  }
  private readonly under=(x:number,z:number)=>this.city.land?.ground(x,z)??NaN
  /** Everything within reach of a person's feet has been built. */
  private surrounded(){
    const d=this.flight.distance,c=this.course
    if(!this.loaded)return false
    if(d>=0&&d<c.length&&!this.track.has(Math.floor(d/len)))return false
    for(const st of c.stations)if(Math.abs(st.d-d)<st.half+40&&!this.stations.get(st.index)?.furnished(this.under))return false
    return true
  }
  private *solid():Generator<Shell>{
    const {x,z}=this.flight.position,d=this.flight.distance
    for(const [i,b] of this.track)if(Math.abs((i+.5)*len-d)<90)yield* shells(b.group,this.kit)
    for(const s of this.stations.values())if(!s.pending)for(const b of s.solid)yield* shells(b.group,this.kit,b.shift)
    for(const group of this.city.solid(x,z))yield* shells(group,this.kit)
    for(const group of this.rivers.solid())yield* shells(group,this.kit)
  }
  /** Goes up when something near the ground is built or taken away. */
  private works=0
  private town=0
  wreck?:Wreck
  private wrecked?:WreckedTrain
  private effects?:WreckEffects
  private emergency?:Emergency
  private outlook?:WreckEye
  private place?:T.Vector3
  private angle=0
  /** Seconds since the train came to rest. */
  private after=0
  /** Work out how the derailment goes. The length depends on it. */
  crash(){
    const incident=this.sim.derailment
    if(!incident||this.wreck)return
    const c=this.course,others=[...(this.traffic?.cars??[]),...(this.traffic?.passingCars??[])].filter(car=>car.visible)
    const around:Surroundings={ground:(x,z)=>this.city.ground(x,z),roof:(x,z)=>this.city.roof(x,z),
      siding:(x,z)=>!!this.city.land?.onTrack(x,z,1.5,1.5,0),beside:(d,side)=>{
      const p=c.frame(d)
      let room=Infinity
      for(const {position:q} of others){
        const x=q.x-p.x,z=q.z-p.z
        if(Math.abs(x*p.dx+z*p.dz)>26)continue
        const lateral=(z*p.dx-x*p.dz)*side
        if(lateral>1)room=Math.min(room,lateral-3.3)
      }
      return room
    }}
    const wreck=this.wreck=new Wreck(c,incident,around)
    incident.duration=wreck.duration
    incident.impacts=heard(wreck.impacts).map(({at,force,car,kind})=>({at,force,car,kind}))
    this.runDown(trampled(c,wreck,incident.position,this.train.width))
    this.wrecked=new WreckedTrain(this.train,wreck)
    this.effects=new WreckEffects(this.kit,wreck,this.train.cars.length,this.train.length,this.train.width)
    this.scene.add(this.wrecked.group,this.effects.group)
  }
  private gaps:Gap[]=[]
  /** Sections of track to build again, one in a frame. */
  private stale:number[]=[]
  private runDown(list:Gap[]){
    const all=[...this.gaps,...list]
    flatten(this.course,this.gaps=list)
    this.stale=[...this.track.keys()].filter(i=>all.some(g=>g.a<(i+1)*len&&g.z>i*len))
  }
  /** Fire engines, ambulances and police cars, once the train has stopped. */
  private callHelp(){
    const {wreck,sim,course:c}=this,land=this.city.land
    if(!wreck||this.emergency)return
    const around={ground:(x:number,z:number)=>this.city.ground(x,z),roof:(x:number,z:number)=>this.city.roof(x,z),
      onTrack:(x:number,z:number,w:number,l:number,yaw:number)=>!!land?.onTrack(x,z,w,l,yaw),water:(x:number,z:number)=>!!land?.water(x,z),overpass:(x:number,z:number)=>!!land?.overpass(x,z),street:(x:number,z:number)=>land?.street(x,z),woods:(x:number,z:number)=>!!land?.wooded(x,z),
      yard:(x:number,z:number)=>!!land?.yard(x,z)}
    const d=sim.derailment!.position+c.halfTrain-c.lengthOfCar*(sim.derailment!.car+1)
    this.emergency=new Emergency(this.kit,responders(c,d,wreck,this.train.cars.length,this.train.width,around))
    this.scene.add(this.emergency.group)
    const near=this.emergency.places.slice(0,3)
    this.place=undefined
    if(near.length){
      const spots=near.map(p=>new T.Vector3(p.x,p.y+1.4,p.z))
      this.place=spots.reduce((v,p)=>v.add(p),new T.Vector3()).divideScalar(near.length)
      const {position,side,car}=sim.derailment!
      this.angle=sceneAngle(c,wreck,position,side,car,this.place,around,spots)
    }
    // The police keep the traffic away from them.
    land?.traffic?.close(this.emergency.places)
  }
  /** Back to the intact train, a while before the derailment. */
  restore(){
    if(this.emergency)this.city.land?.traffic?.close([])
    this.wrecked?.dispose();this.effects?.dispose();this.emergency?.dispose()
    this.wreck=this.wrecked=this.effects=this.emergency=this.outlook=undefined
    this.after=0
    this.runDown([])
    this.train.setPower(1,0)
    this.saloonMonitor?.setPower(1)
  }
  private lookOut(){
    const {wreck,sim,mode}=this,incident=sim.derailment
    this.outlook=undefined
    if(!wreck||!incident||!outside(mode))return
    if(sim.phase==='end')this.callHelp()
    const place=this.emergency&&this.place
    this.outlook=wreckEye(mode==='scene'&&!place?'exterior':mode,this.course,wreck,incident.position,incident.side,incident.car,
      incident.elapsed,this.after,this.rot.x,this.rot.y,Math.max(0,1.28-this.camera.aspect),
      {ground:(x,z)=>this.city.ground(x,z),roof:(x,z)=>this.city.roof(x,z)},place,this.angle)
  }
  /** The eye is above the ground although the track is not. */
  private get surfaced(){return !!this.outlook?.sky&&!!this.wreck?.closed}
  traffic?:Traffic
  private intercity?:IntercityTraffic
  private snapshot?:{vehicles:Vehicle[],now:number}
  car=0
  sitting=false
  private aimSide=1
  get riding(){return this.mode==='passenger'||this.mode==='window'}
  get listenerCar(){return this.riding?this.car:0}
  private ambient=new T.HemisphereLight(0xe1edff,0x887568,1.1)
  private direct=new T.DirectionalLight(0xfff2d8,1.39)
  private lamp=new T.SpotLight(0xfff4dd,240,147,.38,.64,1.23)
  private fill=new T.SpotLight(0xe5ebff,78,46,.76,.86,1.48)
  private dots=[0,1,2,3].map(()=>new T.PointLight(0xffedce,10,12,1.75))
  private bounce=new T.PointLight(0xd4edff,6,9,1.96)
  private fog=new T.FogExp2(0x070c12,.012)
  private pmrem?:T.PMREMGenerator
  private env?:T.WebGLCubeRenderTarget
  private daylightEnv?:T.WebGLCubeRenderTarget
  private sunTarget=new T.Vector3()
  private localEnv?:T.WebGLCubeRenderTarget
  private reflectionAt=-1
  private shadowPlane=new T.PlaneGeometry()
  private contacts:T.Mesh[]=[]
  private lightMinute=-1
  private day:LightMode='day'
  private rot={x:0,y:0}
  private desk=false
  private fov=0
  private eyeDistance=0
  private portals:{at:number;out:number}[]=[]
  private point=new T.Vector3()
  private focus=new T.Vector3()
  private resolution=new ResolutionPolicy()
  private closed=false
  private loaded=false
  private canvas:HTMLCanvasElement
  private offset=0
  private seat=0
  private signal=new AbortController()
  onDrag:()=>void=()=>{}
  constructor(canvas:HTMLCanvasElement,sim:Simulation,net:Network,mode:CameraType,feed?:{vehicles:Vehicle[],now:number}){
    this.canvas=canvas;this.snapshot=feed
    this.renderer=new T.WebGLRenderer({canvas,powerPreference:'high-performance',antialias:false,alpha:false,stencil:false})
    this.renderer.info.autoReset=false
    this.renderer.shadowMap.enabled=prefs.quality!=='low'
    this.renderer.shadowMap.type=T.PCFShadowMap
    this.renderer.toneMapping=T.NoToneMapping
    this.renderer.outputColorSpace=T.SRGBColorSpace
    this.film=new Film(this.renderer)
    this.sim=sim;this.course=sim.course;this.net=net;this.mode=mode
    for(const [i,[at,under]] of sim.course.track.zones.entries()){
      if(i&&sim.course.track.zones[i-1][1]!==under)this.portals.push({at,out:under?-1:1})
    }
    if(this.course.line.code.startsWith('K')){this.camera.far=13000;this.camera.updateProjectionMatrix()}
    this.city=new Skyline(this.scene,this.kit,this.course)
    this.flight=new Flight(this.course,{
      ground:(x,z)=>this.course.line.code.startsWith('K')?Math.max(this.city.ground(x,z),riverSurface(x,z)):this.city.ground(x,z),
      open:(x,z)=>!!this.city.land?.open(x,z),
      solids:new Solids(),ready:()=>this.surrounded(),stamp:()=>this.works,shells:()=>this.solid()
    })
    this.passages=new Passages(this.course,()=>this.city.land)
    this.rivers=new Rivers(this.course,this.kit,this.scene)
    if(this.course.line.code.startsWith('K'))this.riverBus=new RiverBus(this.scene)
    this.scene.fog=this.fog
    this.direct.castShadow=true
    this.direct.shadow.mapSize.set(2048,2048)
    Object.assign(this.direct.shadow.camera,{top:16,bottom:-16,left:-16,right:16,near:1,far:64})
    this.direct.shadow.camera.updateProjectionMatrix()
    this.direct.shadow.bias=-.00027;this.direct.shadow.normalBias=.014;this.direct.shadow.radius=4.2
    this.lamp.castShadow=true
    this.lamp.shadow.mapSize.set(1024,1024)
    this.lamp.shadow.bias=-.00026;this.lamp.shadow.normalBias=.021;this.lamp.shadow.radius=2.1
    this.scene.add(this.ambient,this.direct,this.direct.target,this.lamp,this.lamp.target,this.fill,this.fill.target,this.bounce,...this.dots)
    this.resize()
    this.attach()
  }
  async open(progress:(message:string)=>void){
    progress(tr('軌道とマテリアルを読み込み中','Loading track and materials'))
    const sim=this.sim
    if(sim.course.line.code.startsWith('K'))this.weather=new WeatherEffects(this.scene,this.kit)
    if(/^K[2-8]/.test(sim.course.line.code))this.dispatch=new Dispatch(sim,this.net)
    if(sim.course.line.code.startsWith('K'))this.intercity=new IntercityTraffic(this.scene,this.course)
    let timetable:Awaited<ReturnType<typeof freeTimetable>>
    await Promise.all([
      freeTimetable(sim,this.net).then(t=>{timetable=t}),
      this.intercity?.open(),
      this.dispatch?.load(sim),
      this.kit.load(v=>{if(!this.closed)progress(tr('照明とマテリアル　','Lighting and materials · ')+Math.round(v*100)+'%')},this.course.line.code==='G'),
      this.city.load(),this.rivers.load(),this.course.line.code.startsWith('K')?undefined:preloadTrainAds(),
      ...(this.course.line.code.startsWith('K')?['Korail','Seoul'].flatMap(family=>[500,700].map(weight=>
        document.fonts.load(weight+' 36px "'+family+'"','서울역 나가는 곳').catch(()=>[]))):[]),
      document.fonts.load('700 45px "Noto Sans JP Variable"',sim.course.line.stops.map(s=>s.name).join('')+'出口停先発各駅停車方面号車優先席'),
      document.fonts.load('700 45px "Inter Variable"','1234567890 TOKYO SUBWAY'),
      document.fonts.load('600 30px "Barlow Condensed"','0123456789 ABC Ginza')
    ])
    if(this.closed)return
    progress(tr('車両・ホームを配置中','Setting up trains and platforms'))
    this.pmrem=new T.PMREMGenerator(this.renderer)
    this.env=this.pmrem.fromEquirectangular(this.kit.stationEnv)
    this.scene.environment=this.env.texture
    if(this.course.line.code.startsWith('K'))this.daylightEnv=this.pmrem.fromEquirectangular(this.kit.sky)
    this.buildTrain()
    if(this.snapshot)this.traffic=new Traffic(this.scene,this.course,sim.position,this.snapshot.vehicles,this.snapshot.now,timetable,sim.elapsed)
    this.contacts=this.train.cars.map(()=>{
      const mesh=new T.Mesh(this.shadowPlane,this.kit.material('shadow'))
      mesh.scale.set(this.train.width*1.83,this.train.length*1.57,1)
      mesh.renderOrder=1
      this.scene.add(mesh)
      return mesh
    })
    this.switchTo(this.mode)
    this.updateSettings()
    if(this.film.colorSpace==='HDR'&&prefs.quality!=='low')this.film.blendProbe(this.env,this.env,.5)
    const buildings=this.city.prepare(this.day)
    this.advance()
    this.locate()
    this.lights(false)
    progress(tr('光源と反射を準備中','Preparing lights and reflections'))
    try{
      await this.film.prepare(this.scene,this.camera)
    }finally{buildings?.dispose()}
    if(this.closed)return
    this.loaded=true
    this.render()
  }
  private saloonMonitor?:SaloonMonitor
  private buildTrain(){
    const sim=this.sim
    const {train:spec,code,stops}=this.course.line
    const service=sim.plan.train?.number??(code.startsWith('K1')?'0107':code.startsWith('K')?spec.number:'21S')
    this.train=makeTrain(spec.code==='KeX'?'KeX':code,sim.destination,service,stops,
      {vehicle:spec.number,network:this.net,calls:sim.calls.map(st=>st.stop),type:sim.plan.train?.type,
        clock:()=>sim.plan.service?sim.serviceTime:sim.environmentStart/1000+9*3600+sim.elapsed})
    this.train.setInteriorCar(this.listenerCar)
    if(spec.code==='K1'&&spec.number.startsWith('312')||/^K[2-8]/.test(code)){
      this.saloonMonitor=new SaloonMonitor(this.train.cars[0],this.train.cab,this.train.floor,this.train.length,spec.code!=='K1')
    }
    if(code.startsWith('K'))this.passengers=new Passengers(this.scene)
    this.scene.add(...this.train.cars)
    for(const car of this.train.cars)car.traverse(o=>{
      if(o instanceof T.Mesh){
        o.castShadow=!o.material.transparent
        o.receiveShadow=true
      }
    })
  }
  refreshLanguage(){
    this.train?.refreshLanguage()
    for(const station of this.stations.values())station.labels.refreshLanguage()
  }
  /** Printed textures and signs depend on the railway identity. Rebuild
   * only their owners, preserving the exact trip, opposite traffic, camera
   * pose, audio clock and interior selection, including while paused. */
  refreshIdentity(){
    if(!this.loaded||this.closed)return
    this.passengers?.dispose()
    this.saloonMonitor?.dispose()
    this.train.dispose()
    this.buildTrain()
    this.traffic?.refreshIdentity()
    for(const s of this.stations.values())s.dispose()
    this.stations.clear()
    this.core=-999
    this.reflectionAt=-1
    this.render()
  }
  private attach(){
    const signal=this.signal.signal
    const c=this.canvas
    const pointers=new Map<number,[number,number]>()
    let previous=0
    c.addEventListener('pointerdown',e=>{
      c.setPointerCapture(e.pointerId);pointers.set(e.pointerId,[e.clientX,e.clientY]);previous=0
    },{signal})
    c.addEventListener('pointermove',e=>{
      const p=pointers.get(e.pointerId)
      if(!p)return
      const dx=e.clientX-p[0],dy=e.clientY-p[1]
      pointers.set(e.pointerId,[e.clientX,e.clientY])
      if(pointers.size===2){
        const [a,b]=[...pointers.values()]
        const dist=Math.hypot(a[0]-b[0],a[1]-b[1])
        if(previous)this.zoom((previous-dist)*7.5)
        previous=dist
      }else{
        // Zooming in reduces angular travel per CSS pixel. Keep the
        // original larger touch target on short phone screens.
        const gain=(e.pointerType==='touch'?.8:.38)*Math.min(1,this.camera.fov/65)
        this.look(dx*gain,dy*gain)
      }
      this.onDrag()
    },{signal})
    for(const k of ['pointerup','pointercancel'] as const)c.addEventListener(k,e=>pointers.delete(e.pointerId),{signal})
    c.addEventListener('wheel',e=>{
      e.preventDefault()
      const delta=(e.deltaY||e.deltaX)*(e.deltaMode===1?25:e.deltaMode===2?400:1)
      if(e.shiftKey&&this.mode==='cab')this.moveCab(delta*.0007)
      else this.zoom(delta)
      this.onDrag()
    },{signal,passive:false})
    c.addEventListener('dblclick',()=>{
      if(this.mode!=='free'&&this.mode!=='glide')this.reset()
      this.onDrag()
    },{signal})
  }
  moveCab(metres:number){
    if(this.mode!=='cab')return
    const t=this.train,f=this.course.line.train
    const open=openEnd(f.code)
    const rear=crewLimits(f).cabBack
    const limit=open?.28:clamp(rear-t.cab.z-.07,0,.3)
    this.offset=clamp(this.offset+metres,open?-.25:f.code==='Ke'?-.35:-.42,limit)
  }
  turnHead(left:number,up:number){
    const gain=Math.min(1,this.camera.fov/65)
    if(airborneView(this.mode))this.flight.look(this.mode,-left*gain/.005,-up*gain/.004)
    else this.look(left*gain/.00435,up*gain/.0038)
  }
  private baseFov(){
    const aspect=this.camera.aspect
    const extra=this.desk&&this.course.line.code!=='K6'?clamp(1-aspect,0,1)*15:0
    return viewSettings[this.mode]+Math.max(0,1.28-aspect)*17+extra
  }
  zoom(amount:number){
    if(this.mode==='drone')this.flight.zoom(amount)
    else{
      const base=this.baseFov()
      this.fov=clamp(this.fov+amount*.033,25-base,112-base)
    }
  }
  look(dx:number,dy:number){
    if(airborneView(this.mode))return this.flight.look(this.mode,dx,dy)
    this.rot.x+=dx*.00435;this.rot.y=clamp(this.rot.y+dy*.0038,-1.18,1.18)
    if(this.mode==='cab')this.rot.x=clamp(this.rot.x,-2.10,2.10)
    else if(this.mode==='front')this.rot.x=clamp(this.rot.x,-1.46,1.46)
  }
  switchTo(mode:CameraType){
    this.releaseMouse()
    if(airborneView(mode)||this.flying)this.core=-999
    if(airborneView(mode)){
      this.flight.reset(mode,this.sim.position,mode!=='drone'&&this.flying&&this.mode!==mode?this.camera:undefined)
    }
    this.desk=false
    this.mode=mode;this.fov=0;this.rot={x:0,y:0};this.offset=0;this.seat=0
    this.train?.setInteriorCar(this.listenerCar)
    this.sitting=false
    this.aimSide=this.course.doorSide(this.sim.stopped?this.sim.current:this.sim.target)
  }
  passengerChoice(index:number,sitting:boolean){
    this.car=clamp(index,0,this.train.cars.length-1)
    this.train.setInteriorCar(this.car)
    if(this.mode==='window'&&sitting)this.switchTo('passenger')
    this.sitting=sitting;this.offset=0;this.seat=0;this.rot={x:0,y:0}
    this.train.cars[this.car].traverse(o=>{
      if(o instanceof T.Mesh){o.castShadow=!o.material.transparent;o.receiveShadow=true}
    })
  }
  walk(forward:number,across:number){
    if(!this.riding||this.sitting)return
    const len=this.train.length
    const yaw=this.rot.x-(this.mode==='window'?this.aimSide*1.32:0)
    this.offset=clamp(this.offset+forward*Math.cos(yaw)-across*Math.sin(yaw),-len*.68,len*.07)
    this.seat=clamp(this.seat+across*Math.cos(yaw)+forward*Math.sin(yaw),-.56,.58)
  }
  focusDispatch(){
    if(!this.dispatch)return
    this.desk=true
    const six=this.course.line.code==='K6'
    this.rot={x:six?-.724:-.75,y:six?-.076:-.166}
    this.fov=six?-34:-36
  }
  reset(){
    this.releaseMouse()
    if(airborneView(this.mode))this.flight.reset(this.mode,this.sim.position)
    this.desk=false
    this.fov=0;this.rot={x:0,y:0};this.offset=0;this.seat=0
  }
  resize(w?:number,h?:number){
    if(!w||!h){w=this.canvas.clientWidth||window.innerWidth;h=this.canvas.clientHeight||window.innerHeight}
    const quality=prefs.quality
    const ratio=Math.min(quality==='high'?2:quality==='low'?1:1.55,devicePixelRatio||1)
    const cap=quality==='high'?4200000:quality==='low'?960000:2500000
    const m=this.resolution.scale*Math.min(ratio,Math.sqrt(cap/(w*h)))
    const width=Math.round(w*m),height=Math.round(h*m)
    this.renderer.setSize(width,height,false);this.film.resize(width,height,quality!=='low',quality==='low'?0:4)
    this.camera.aspect=w/h;this.camera.updateProjectionMatrix()
  }
  updateSettings(){
    this.lightMinute=-1
    this.updateDay()
    this.reflectionAt=-1
    this.renderer.shadowMap.enabled=prefs.quality!=='low'
    this.resolution.reset()
    this.resize()
  }
  private updateDay(){
    const seoul=this.course.line.code.startsWith('K')
    const clock=seoul?this.sim.environmentStart+this.sim.elapsed*1000:Date.now()
    const minute=Math.floor(clock/60000)
    if(this.lightMinute!==minute){
      this.lightMinute=minute
      this.day=lightingMode(seoul&&prefs.time?'real':prefs.light,clock)
    }
    // A station ahead may add the daylit surface at any moment.
    if(seoul)airportLight(this.kit,this.day)
  }
  private advance(){
    this.updateDay()
    if(airborneView(this.mode))this.flight.update(this.mode,this.sim.position)
    const c=this.course,d=this.flying?this.flight.distance:this.sim.position,key=Math.floor(d/len)
    if(key!==this.core){
      this.core=key
      this.works++
      const back=Math.ceil((c.halfTrain+(this.flying?570:105))/len)
      const front=Math.ceil((c.halfTrain+(this.flying||c.line.code.startsWith('K')&&!c.tunnel(d)?620:330))/len)
      this.extent=[(key-back)*len,(key+front+1)*len]
      for(const [i,b] of this.track)if(i<key-back||i>key+front){b.dispose();this.track.delete(i)}
      for(let i=key-back;i<=key+front;i++){
        if(!this.track.has(i)){
          const b=trackSection(c,this.kit,i*len,(i+1)*len)
          this.track.set(i,b);this.scene.add(b.group)
        }
      }
      // The buildings and sidings attached to Gaehwa extend well beyond the platform.
      const depot=(s:Course['stations'][number])=>c.line.code==='K9'&&s.stop.code==='901'||
        (c.line.code==='K4'||c.line.code==='Kd')&&s.stop.name==='한대앞'
      for(const [i,b] of this.stations)if(depot(b.st)?Math.abs(b.st.d-d)>1260:b.st.d<d-(this.flying?740:340)||b.st.d>d+740){
        b.dispose();this.stations.delete(i)
      }
      for(const s of c.stations)if(!this.stations.has(s.index)&&(depot(s)?Math.abs(s.d-d)<=1200:s.d>=d-(this.flying?680:290)&&s.d<d+680)){
        const station=new Station(c,this.kit,s,this.net,this.scene,this.renderer)
        this.stations.set(s.index,station)
      }
    }
    const again=this.stale.shift(),old=again===undefined?undefined:this.track.get(again)
    if(again!==undefined&&old){
      const b=trackSection(c,this.kit,again*len,(again+1)*len)
      this.track.set(again,b);this.scene.add(b.group);old.dispose()
      this.works++
    }
    let budget=true
    for(const s of this.stations.values()){
      if(s.pending){
        const immediate=!this.loaded||s.st.d-d<435
        if(budget||immediate){s.prepare(immediate);budget=false;this.works++}
      }
      if(!s.pending){
        const near=this.flying&&this.mode!=='drone'&&!!this.city.land&&Math.abs(s.st.d-this.flight.distance)<s.st.half+60
        if(s.visit(near,this.under))this.works++
        const active=this.sim.stopped?this.sim.current:this.sim.target
        s.update(s.st.index===this.sim.current.index?this.sim.doors:0,this.sim.elapsed,
          s.st.index===active.index?this.sim.position:Infinity)
        s.labels.updateBoard?.(this.sim)
      }
    }
    for(const b of this.track.values()){
      updateWayside(b,this.sim)
      if(c.line.code==='Kc')updateGyeongwonCrossings(b,this.sim)
    }
    this.city.update(d,this.day,this.sim.elapsed,this.flying&&this.flight.sky?this.flight.position:this.surfaced?this.outlook!.eye:undefined,this.extent)
    this.rivers.update(d,this.sim.elapsed,this.day)
    if(this.city.revision!==this.town){this.town=this.city.revision;this.works++}
  }
  private locate(){
    const sim=this.sim,c=this.course,d=sim.position,t=this.train
    const front=d+c.halfTrain
    const moving=Math.min(1,sim.speed*.12),time=sim.elapsed
    const incident=sim.derailment
    const strength=prefs.shake&&!incident?moving:0
    const wreck=incident&&this.wreck
    for(let i=0;i<t.cars.length;i++){
      const car=t.cars[i],pos=front-t.length*(i+.5),p=c.coach(pos)
      const yaw=p.yaw
      const sway=strength*(Math.sin((time+i*.3)*4.7)*.003+Math.sin(pos*.59)*.0019+Math.sin(pos*.32)*.0015)
      const cant=c.line.code.startsWith('K')?p.roll:-clamp(c.curvature(pos)*sim.speed**2*.014,-.036,.036)
      car.position.set(p.x,p.y+Math.cos(pos*3.87)*strength*.0017,p.z)
      car.rotation.set(p.pitch+strength*Math.sin(time*3.8)*.0008,yaw,sway+cant,'YXZ')
      if(wreck)wreck.pose(i,incident.elapsed,t.width,{position:car.position,rotation:car.quaternion})
      const contact=this.contacts[i]
      contact.position.copy(car.position);contact.position.y+=.034
      contact.rotation.copy(car.rotation);contact.rotateX(-PI/2)
    }
    t.update(sim.velocity,sim.notch,sim.left,sim.right,time,sim.stopped?sim.current.stop.name:sim.target.stop.name,sim.stopped,sim.lineSpeed,
      c.doorSide(sim.stopped?sim.current:sim.target),sim.stopped?0:sim.target.d-d,this.dispatch?.update(sim),sim.changeover,sim.brakes)
    if(wreck){
      const moment=incident.elapsed+this.after,power=mains(moment)
      t.setPower(power,battery(moment))
      this.saloonMonitor?.setPower(power)
      this.wrecked!.update(incident.elapsed,outside(this.mode)||this.flying?-1:this.listenerCar)
    }
    const a=t.cars[this.listenerCar]
    const camera=this.camera,mode=this.mode
    const small=Math.max(0,1.28-camera.aspect)
    const portrait=this.desk?clamp(1-camera.aspect,0,1):0
    camera.fov=clamp(this.baseFov()+this.fov,25,112)
    // At aerial heights the cab's 35 mm near plane loses metres of
    // depth precision across the Han, causing the river bed to flicker.
    const eye=this.flight.position
    const altitude=this.flying&&this.flight.sky?eye.y-this.city.ground(eye.x,eye.z):0
    camera.near=clamp((altitude-20)*.023,.035,8)
    camera.updateProjectionMatrix()
    const face=sim.stopped?sim.current.side:mix(sim.current.side,sim.target.side,smoothstep(.24,.76,sim.progress))
    const gain=Math.min(1,camera.fov/65)
    const turn=this.rot.x-portrait*.1-this.gaze.x*1.08*gain
    const tilt=this.rot.y-this.gaze.y*.57*gain
    if(airborneView(mode)){
      this.eyeDistance=this.flight.distance
      this.flight.place(camera,mode)
    }else if(this.outlook){
      const {eye,focus,up,fov,distance}=this.outlook
      this.eyeDistance=distance
      camera.fov=clamp(fov+this.fov,20,112)
      camera.updateProjectionMatrix()
      camera.position.copy(eye);camera.up.copy(up);camera.lookAt(focus)
    }else if(outside(mode)){
      const {x:delta,d:pd,height}=exterior(c,front,face,turn,tilt,small)
      this.eyeDistance=pd
      const p=c.place(pd,delta*c.layoutSign(pd),height)
      this.point.set(p.x,p.y,p.z)
      const a=c.place(front-1.62,delta*c.layoutSign(pd)*.24,t.height*.5+tilt*.9)
      this.focus.set(a.x,a.y,a.z)
      const stop=bufferSite(c)
      const endWall=stop?.dir===1&&c.tunnel(stop.face)&&pd>stop.face+1.94
      if(endWall){
        // Keep both the free camera and impact replay inside the tunnel.
        this.eyeDistance=stop.face+1.94
        const eye=c.place(this.eyeDistance,.86*c.layoutSign(front),2.7)
        this.point.set(eye.x,eye.y,eye.z)
        camera.fov=Math.max(camera.fov,87)
        camera.updateProjectionMatrix()
      }
      camera.position.copy(this.point);camera.up.copy(worldUp);camera.lookAt(this.focus)
    }else{
      let yaw=0,pitch=0
      if(mode==='cab'){this.point.copy(t.cab);this.point.z+=this.offset;pitch=c.line.code.startsWith('K')?-.17:-.127}
      if(mode==='front'){this.point.set(0,t.floor+1.36,-t.length/2-.22);pitch=-.046}
      if(mode==='passenger'){
        this.point.copy(t.passenger);pitch=-.089
        if(this.sitting){
          const seat=passengerSeat(c.line.train,this.listenerCar,-this.aimSide)
          this.point.set(seat.side*(t.width/2-.432),t.floor+1.13,seat.z)
          yaw=seat.side*1.16;pitch=-.012
        }
      }
      if(mode==='window'){this.point.set(.12*this.aimSide,t.floor+1.4,t.doors.at(-1)!-.08);yaw=-this.aimSide*1.32;pitch=-.04}
      if(this.riding){this.point.z=clamp(this.point.z+this.offset,-t.length/2+2.9,t.length/2-(this.car===t.cars.length-1?2.92:1));this.point.x+=this.seat}
      this.eyeDistance=front-(this.listenerCar+.5)*t.length-this.point.z
      camera.position.copy(this.point).applyQuaternion(a.quaternion).add(a.position)
      camera.quaternion.copy(a.quaternion)
      camera.rotateY(yaw+turn)
      camera.rotateX(clamp(pitch+tilt-.0015*sim.accel,-1.46,1.46))
    }
  }
  private lights(probes=true){
    const sim=this.sim,c=this.course,head=sim.position+c.halfTrain
    const camd=this.eyeDistance
    const s=c.nearest(camd),pt=c.frame(camd)
    const airborne=this.flying&&this.flight.sky||this.surfaced
    const underground=this.flying||this.surfaced?!airborne:c.tunnel(camd)
    const hall=s.stop.code==='P144-1'?gwangmyeongLayout(s.d,c.dir):undefined
    const atrium=hall&&!airborne?smoothstep(hall.start-10,hall.start+16,camd)*(1-smoothstep(hall.end-16,hall.end+10,camd)):0
    const south=(camd-s.d)*c.dir
    const roof=!airborne&&s.stop.name==='용산'
      ?1-smoothstep(-10,5,Math.abs(south)-(c.track.han?(south>0?177.8:174):134)):0
    // Halls reach far past the short platforms of the light lines.
    const indoors=this.flying?withinHall(c,s,this.camera.position,camd):0
    const station=airborne?0:Math.max(atrium,roof,indoors,1-smoothstep(s.half-2,s.half+19,Math.abs(camd-s.d)))
    const light=this.day,nightTime=light==='night',twilight=light==='dusk'
    const sun=nightTime?.028:twilight?.42:1
    if(this.kit.has('canopy-lamp')){
      const tube=nightTime?3.6:twilight?2.4:.62
      for(const vertex of [false,true])this.kit.material('canopy-lamp',vertex).color.setRGB(tube,tube*.99,tube*.94)
    }
    if(hall&&this.kit.has('gwangmyeong-glazing')){
      for(const vertex of [false,true]){
        this.kit.material('gwangmyeong-glazing',vertex).color.setRGB(.012+.98*sun,.024+.98*sun,.056+.94*sun)
      }
    }
    // Camera-relative grading also follows a rear passenger still in the
    // tunnel when the cab has already emerged. The sky can be visible long
    // before direct sun reaches the current eye position.
    let outside=underground?0:1,sky=outside
    if(!airborne)for(const gate of this.portals){
      const ray=(camd-gate.at)*gate.out
      if(Math.abs(ray)<28)outside=smoothstep(-19,17,ray)
      if(underground&&ray<=1)sky=Math.max(sky,smoothstep(-210,-42,ray))
    }
    const skyMap=light==='day'?this.kit.sky:this.kit.darkSky
    this.scene.background=sky>0?skyMap:dark
    this.scene.backgroundIntensity=(nightTime?.022:twilight?.72:.64)*sky
    this.scene.backgroundBlurriness=0
    const surface=this.daylightEnv&&!underground
    const reflection=surface&&!nightTime?this.daylightEnv:this.env
    this.scene.environment=reflection!.texture
    this.scene.environmentRotation.y=surface?0:pt.yaw+PI*.25
    const exteriorLight=(outside+.52*atrium)*sun
    // Overhead station fixtures illuminate the platform, not the whole city.
    // Only the enclosed part of the camera's portal blend needs global fill.
    const interior=station*(this.daylightEnv?1-outside:1)
    this.film.daylight=this.daylightEnv?outside:0
    this.scene.environmentIntensity=.065+.285*interior+(surface?.27:.36)*exteriorLight
    // Inside a hall above the ground the lamps count, not the sun, as they do
    // in the halls below it.
    const room=airborne?indoors:0
    // Rows of ceiling fittings light a Seoul platform from straight above, and
    // pale stone floors return the light to the ceiling. A slanted key light
    // would lay sun-like column shadows across the floor.
    const fittings=c.line.code.startsWith('K')?interior:0
    this.ambient.intensity=.091+mix(.58,.95,fittings)*interior+(surface?1.15:.99)*exteriorLight*(1-.44*roof)
    this.ambient.intensity=mix(this.ambient.intensity,1.25,room)
    this.ambient.groundColor.setHex(0x887568).lerp(paleFloor,Math.max(fittings,room))
    // Keep the shadow receiver in front of the eye, including when looking
    // out of the side windows. Preserve the tighter frustum underground.
    const radius=surface?38:16,cam=this.direct.shadow.camera
    if(cam.top!==radius){
      Object.assign(cam,{top:radius,bottom:-radius,left:-radius,right:radius,far:surface?166:64})
      cam.updateProjectionMatrix()
      this.direct.shadow.bias=surface?-.00009:-.00027
      this.direct.shadow.radius=surface?2.4:4.2
    }
    const aim=this.camera.getWorldDirection(this.sunTarget)
    const dx=pt.x+(surface?aim.x*19:0),dz=pt.z+(surface?aim.z*19:0),scale=surface?2.7:1
    const slant=mix(12,2.6,fittings)*scale
    this.direct.position.set(dx-slant,pt.y+22*scale,dz-slant)
    this.direct.target.position.set(dx,pt.y,dz)
    this.direct.intensity=(.05+mix(1.42,.86,fittings)*interior+(surface?1.97:2.46)*exteriorLight)*(1-.94*roof)
    this.direct.color.set(0xf2f8ff).lerp(twilight?sunset:nightTime?moonlit:sunlit,outside)
    const luminaire=(light:T.SpotLight,start:number,end:number,sy:number,ey:number)=>{
      const a=c.frame(start),b=c.frame(end)
      light.position.set(a.x,a.y+sy,a.z);light.target.position.set(b.x,b.y+ey,b.z)
    }
    luminaire(this.lamp,head+.33,head+29,2.6,1.35)
    luminaire(this.fill,head+.53,head+12,1.37,.67)
    const moment=this.wreck?sim.derailment!.elapsed+this.after:0,power=this.wreck?mains(moment):1
    const headlight=sim.headlight&&power>.5,foglight=sim.foglight&&power>.5
    this.train.setLamps(headlight,foglight)
    this.lamp.intensity=headlight?mix(132-74*station,nightTime?124:8,outside):0
    // Reuse the lower, wider cone for warm, short-range fog illumination.
    // Keeping the number of lights constant avoids a shader rebuild.
    this.fill.color.setHex(foglight?0xffd48b:0xe5ebff)
    this.fill.distance=foglight?37:78
    this.fill.angle=foglight?1.04:.72
    this.fill.intensity=(headlight?mix(63-26*station,nightTime?51:4,outside):0)+(foglight?94:0)
    if(this.outlook&&this.wreck?.closed&&!this.surfaced){
      // Nothing lights a tunnel once the train is dark. Work lamps by the lens.
      const {eye,focus}=this.outlook
      this.fill.position.copy(eye).y+=.4;this.fill.target.position.copy(focus)
      this.fill.color.setHex(0xfff0d8);this.fill.angle=1.04;this.fill.distance=78
      this.fill.intensity=mix(150,20,power)
    }
    // Recycle a fitting only where its falloff is zero on BOTH ends.
    const m=Math.floor((camd-1.25)/7.5)
    for(let i=0;i<this.dots.length;i++){
      const light=this.dots[i],n=m+i-1
      const dist=n*7.5+1.25
      const at=c.nearest(dist)
      const inStation=Math.abs(at.d-dist)<at.half||!airborne&&indoors>0&&alongHall(at,dist)
      const side=n%2===0?-1:1
      const x=inStation?(n%2===0?at.side*2.16:-at.side*1.18):side*(isTube(c,dist)?1.94:side>0?gapAt(c,dist)+1.93:1.94)
      const story=inStation&&this.flying&&(!airborne||room>0)?stationHall(at)?.y??Infinity:Infinity
      // A hall under the platforms takes the lamps only for somebody inside it.
      const upper=story<0&&this.camera.position.y-pt.y>story+3?Infinity:story
      const pos=c.place(dist,x*c.layoutSign(dist),this.camera.position.y-pt.y>upper+.8?upper+2.45:inStation?3.98:2.55)
      // Seoul's platform tubes are all daylight white. The older warm mix
      // turned pale ceiling panels brown.
      light.color.set(inStation?n%2?0xecf5ff:c.line.code.startsWith('K')?0xf6f7fb:0xffedcb:0xbbd5ff)
      light.position.set(pos.x,pos.y,pos.z)
      const fixture=c.tunnel(dist)?1:roof>.2?.8*roof:!this.daylightEnv?.42:inStation?mix(.94,.21,sun):0
      light.intensity=(inStation?17.8:3.1)*mix(fixture,1,room)*(1-smoothstep(9,15,Math.abs(dist-camd)))
    }
    const centre=this.train.cars[this.listenerCar].position
    this.bounce.position.copy(centre).y+=this.train.floor+1.82
    this.bounce.intensity=(.92+.84*station)*(.12+.88*power)
    this.bounce.color.setHex(power<.5?0xff9a4a:0xd4edff)
    if(this.wreck){
      const glow=mix(.10,nightTime?.12:twilight?.42:1,outside)
      this.effects!.update(moment,this.camera.position,glow)
      // Out of doors the tunnel lamps are free. They carry the beacons.
      if(this.emergency){
        this.emergency.update(moment)
        if(outside>.5)this.dots.forEach((dot,i)=>this.emergency!.light(i,moment,dot))
      }
    }
    this.fog.color.copy(dark).lerp(inside,station*.65).lerp(nightTime?night:twilight?dusk:skyBlue,outside)
    const seoul=c.line.code.startsWith('K')
    this.fog.density=mix(.0175-.0057*station,seoul?(nightTime?.00104:.00073):nightTime?.0045:.00116,outside)
    if(atrium)this.fog.density=mix(this.fog.density,.0034,atrium)
    if(seoul&&outside&&!nightTime)this.scene.backgroundIntensity*=1.48
    this.film.exposure=mix(mix(.94-.17*station,nightTime?1.01:twilight?.81:.57,outside),.77,room)
    this.weather?.update({camera:this.camera,train:this.train,sim,mode:this.mode,weather:prefs.weather,day:this.day,
      ambient:this.ambient,direct:this.direct,fog:this.fog,outside,station,eyeDistance:camd})
    if(probes&&!surface&&station>.02&&prefs.quality!=='low'&&this.film.colorSpace==='HDR'){
      if(this.reflectionAt!==s.index)this.captureEnvironment(s.index,s.d)
      if(this.localEnv){
        const blend=smoothstep(.02,.96,station)
        this.scene.environment=this.film.blendProbe(this.env!,this.localEnv,blend,this.scene.environmentRotation.y)
        this.scene.environmentRotation.y=0
        this.scene.environmentIntensity=mix(this.scene.environmentIntensity,.16+.52*station,blend)
      }
    }
  }
  /** A train-free radiance probe so the actual lights and coloured walls of a
   * station are present in the polished paint, steel and cab windows. */
  private captureEnvironment(index:number,d:number){
    const at=this.course.frame(d)
    const target=new T.WebGLCubeRenderTarget(256,{type:T.HalfFloatType})
    const camera=new T.CubeCamera(.2,94,target)
    camera.position.set(at.x,at.y+2.22,at.z)
    const objects=[...this.train.cars,...this.contacts,...(this.traffic?.cars??[])]
    const flags=objects.map(o=>o.visible)
    objects.forEach(o=>o.visible=false)
    // Zero power, not visibility. Removing a lamp changes the compiled
    // shader's light count and can force a synchronous driver compilation
    // in the very first reflection face as the train enters each station.
    const localLights=[this.bounce,this.fill,this.lamp,...(this.traffic?[this.traffic.light]:[])]
    const power=localLights.map(light=>light.intensity)
    for(const light of localLights)light.intensity=0
    const shadows=this.renderer.shadowMap.autoUpdate
    this.renderer.shadowMap.autoUpdate=false
    this.renderer.shadowMap.needsUpdate=true
    try{
      camera.update(this.renderer,this.scene)
      this.localEnv?.dispose()
      this.localEnv=this.pmrem!.fromCubemap(target.texture)
      this.reflectionAt=index
    }finally{
      this.renderer.shadowMap.autoUpdate=shadows
      objects.forEach((o,i)=>o.visible=flags[i])
      localLights.forEach((light,i)=>light.intensity=power[i])
      target.dispose()
    }
  }
  checkContact(){
    const s=this.sim
    if(!s.brakes||s.mode!=='drive'||s.phase!=='driving'||s.ato)return
    const hit=trainContact(this.train,this.traffic,this.intercity)
    if(hit)s.derail('collision',hit.car,hit.side)
  }
  render(now=performance.now(),unloading=0){
    if(!this.loaded||this.closed)return
    this.after=this.wreck?unloading:0
    this.lookOut()
    if(prefs.quality==='auto'&&this.resolution.sample(now))this.resize()
    this.advance();this.locate()
    this.passengers?.update(this.train,this.sim,this.listenerCar,this.camera.position,prefs.passengers&&!(this.wreck&&this.sim.derailment!.elapsed>.8),this.wreck?0:unloading)
    this.lights()
    if(!this.sim.derailment){
      this.traffic?.update(this.sim.position,this.sim.elapsed,this.sim.plan.service?undefined:this.sim.environmentStart/1000+this.sim.elapsed)
      this.intercity?.update(this.sim,this.traffic?.cars)
    }
    if(this.riverBus){
      const s=this.sim
      const clock=s.plan.service?s.serviceTime:s.environmentStart/1000+9*3600+s.elapsed
      updateStreetWalkers(this.kit,this.scene,this.camera.position,s.elapsed,clock,prefs.passengers,prefs.quality==='low')
      this.riverBus.update(this.camera.position,clock,this.day,prefs.quality==='low')
    }
    if(prefs.quality!=='low')this.rivers.reflect(this.renderer,this.camera,this.flying?this.eyeDistance:this.sim.position,this.day)
    if(this.mode==='cab'&&!this.wreck)this.saloonMonitor?.update(this.renderer,this.scene,now,prefs.quality==='low')
    this.film.render(this.scene,this.camera)

  }
  dispose(){
    if(this.closed)return
    this.closed=true;this.signal.abort()
    this.restore()
    for(const b of this.track.values())b.dispose()
    for(const b of this.stations.values())b.dispose()
    this.track.clear();this.stations.clear()
    this.passengers?.dispose()
    this.saloonMonitor?.dispose()
    this.weather?.dispose()
    this.intercity?.dispose()
    disposeStreetWalkers(this.kit)
    this.city.dispose();this.riverBus?.dispose();this.rivers.dispose();this.traffic?.dispose();this.train?.dispose();this.env?.dispose();this.daylightEnv?.dispose();this.pmrem?.dispose()
    this.direct.shadow.dispose();this.lamp.shadow.dispose()
    this.localEnv?.dispose();this.shadowPlane.dispose()
    this.kit.dispose();this.film.dispose();this.renderer.dispose()
    this.renderer.forceContextLoss()
    this.scene.clear()
  }
}
