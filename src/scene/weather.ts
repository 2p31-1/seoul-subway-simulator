import * as T from 'three'
import type {Train} from '../train/index.ts'
import type {Simulation} from '../simulation.ts'
import type {CameraType} from '../game.ts'
import {mirrorLayer} from './seoul-facades.ts'
import {cheongdamRoofEnd,spans} from './bridges.ts'
import {yeongjongSpan} from './yeongjong.ts'
import {gapAt} from './way.ts'
import type {LightMode,Surfaces} from './materials.ts'
import type {Weather} from '../seoul/environment.ts'

type WeatherFrame={
  camera:T.PerspectiveCamera
  train:Train
  sim:Simulation
  mode:CameraType
  weather:Weather
  day:LightMode
  ambient:T.HemisphereLight
  direct:T.DirectionalLight
  fog:T.FogExp2
  outside:number
  station:number
  eyeDistance:number
}

const daylightHaze=new T.Color(0xbad4e6)
const tints={
  cloudy:{sun:.37,ambient:1.32,fog:.00144,day:0xc3cfd8,dusk:0x7b7881,night:0x202b3f},
  rain:{sun:.18,ambient:1.14,fog:.00292,day:0xa9b6c1,dusk:0x5a6171,night:0x1d293e},
  snow:{sun:.24,ambient:1.47,fog:.00375,day:0xd8dfe3,dusk:0x777f91,night:0x334053},
  fog:{sun:.15,ambient:1.35,fog:.0102,day:0xc6cacc,dusk:0x807d85,night:0x364257}
}
const skyVertex=`
varying vec3 ray;
void main(){
  ray=position;
  vec4 p=projectionMatrix*vec4(mat3(viewMatrix)*position,1.);
  gl_Position=p.xyww;
}`
const skyFragment=`
uniform vec3 horizon;
uniform float seconds,cover,textureStrength;
varying vec3 ray;
float hashSky(vec2 p){
  vec3 p3=fract(vec3(p.xyx)*.1031);
  p3+=dot(p3,p3.yzx+33.33);
  return fract((p3.x+p3.y)*p3.z);
}
float octaveSky(vec2 p){
  vec2 a=floor(p),s=fract(p);
  s=s*s*(3.-2.*s);
  return mix(mix(hashSky(a),hashSky(a+vec2(1,0)),s.x),
    mix(hashSky(a+vec2(0,1)),hashSky(a+1.),s.x),s.y);
}
void main(){
  vec3 d=normalize(ray);
  vec2 p=d.xz*2.25/max(.03,d.y+.147)+seconds*vec2(.004,.001);
  float cl=0.,w=.505;
  for(int i=0;i<5;i++){
    cl+=w*octaveSky(p);w*=.51;
    p=mat2(1.54,-1.38,1.38,1.54)*p;
  }
  float high=smoothstep(-.06,.46,d.y);
  float sunBreak=pow(max(0.,dot(d,normalize(vec3(-.43,.72,-.52)))),7.);
  vec3 clouds=horizon*mix(vec3(1.),vec3(.64,.71,.78)+textureStrength*(cl-.41)*1.56,high);
  clouds+=horizon*sunBreak*textureStrength*max(0.,.93-cl)*2.;
  gl_FragColor=vec4(clouds,cover);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`

// Both precipitation and accumulation use the same footprint. Keep the
// upper roadway exposed, including when viewed from above the bridge.
const bridgeMask=`
uniform vec4 deck,carriageway,deckPlane;
bool belowRoad(float along,float lateral,float y){
  if(deck.w==0.||y>deckPlane.x+along*deckPlane.y)return false;
  return (along>=deck.x&&along<=deck.y&&abs(lateral-deck.z-along*deckPlane.z)<deck.w)
    ||(along>=carriageway.x&&along<=carriageway.y&&abs(lateral-carriageway.z-along*deckPlane.w)<carriageway.w);
}
`

// One indexed quad per drop/flake. Wrap a world-anchored field around the
// viewer rather than moving a screen overlay with the camera. The trail is
// projected from the relative velocity of the train and falling water.
const dropsVertex=`
${bridgeMask}
attribute vec4 seed;
uniform float seconds,snow,amount,roofY,speed;
uniform vec4 track;
uniform vec3 platform;
uniform vec2 opening,halfCoach;
uniform vec4 coaches[12];
uniform int carCount;
varying vec2 loc;
varying float density;
void main(){
  vec3 volume=vec3(72.,24.,72.);
  float clock=seconds+37.*seed.x;
  vec3 fall=mix(vec3(1.95,-13.5-6.*seed.w,.53),vec3(1.15,-1.18-1.32*seed.w,.57),snow);
  vec3 travel=fall*seconds+snow*vec3(sin(clock*1.4),.12*cos(clock),cos(clock*1.9))*.67;
  vec3 delta=mod(seed.xyz*volume+travel-cameraPosition+volume*.5,volume)-volume*.5;
  vec3 p=cameraPosition+delta;
  vec2 forward=track.zw;
  float along=dot(p.xz-track.xy,forward);
  float lateral=dot(p.xz-track.xy,vec2(-forward.y,forward.x));
  float distance=length(delta);
  density=amount*(1.-smoothstep(20.,35.,distance))*smoothstep(.37,1.65,distance);
  if(along<opening.x||along>opening.y)density=0.;
  if(belowRoad(along,lateral,p.y))density=0.;
  if(along>platform.x&&along<platform.y&&abs(lateral)<platform.z&&p.y<roofY+2.82)density=0.;
  if(p.y<roofY+.3){
    for(int i=0;i<12;i++){
      if(i>=carCount)break;
      vec4 car=coaches[i];
      vec2 offset=p.xz-car.xy;
      if(abs(dot(offset,car.zw))<halfCoach.x&&abs(dot(offset,vec2(-car.w,car.z)))<halfCoach.y)density=0.;
    }
  }
  if(density<=.001){gl_Position=vec4(2.,2.,2.,1.);return;}
  vec3 trail=fall-vec3(forward.x,0.,forward.y)*speed;
  vec3 point=(viewMatrix*vec4(p,1.)).xyz;
  vec3 shift=mat3(viewMatrix)*trail*mix(.021,.007,snow)*(.58+seed.w*.61);
  vec2 segment=shift.xy-shift.z*point.xy/min(point.z,-.12);
  float size=mix(.005+.00054*distance,.011+.012*seed.w+.00063*distance,snow);
  vec2 axis=normalize(segment+vec2(.000001));
  point.xy+=position.y*(segment*.5+axis*size)+position.x*vec2(-axis.y,axis.x)*size;
  loc=position.xy;
  density*=(.48+seed.w*.52)*mix(.44,.84,snow);
  gl_Position=projectionMatrix*vec4(point,1.);
}`
const dropsFragment=`
uniform vec3 dropColor;
uniform float snow;
varying vec2 loc;
varying float density;
void main(){
  float a=mix((1.-abs(loc.x))*(1.-loc.y*loc.y),1.-smoothstep(.12,1.,dot(loc,loc)),snow);
  gl_FragColor=vec4(dropColor,a*density);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`

// Condensation beads on the outside face of actual coach windows. Opaque
// mullions and the driving desk still occlude the highlights through depth.
const glassVertex=`
varying vec2 surface;
uniform vec2 dimensions;
void main(){
  surface=uv*dimensions;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}`
const glassFragment=`
varying vec2 surface;
uniform vec2 dimensions;
uniform float seconds,amount;
uniform vec3 dropColor;
vec3 bead(vec2 p,float speed){
  // Measure the footprint before fract(). At a cell boundary the neighbour
  // belongs to a different drop, which would leave a bright square outline.
  vec2 pixel=fwidth(p);
  vec2 grid=floor(p);
  vec3 seed=fract(vec3(grid.xyx)*vec3(.1199,.1841,.1177));
  seed+=dot(seed,seed.yzx+13.51);
  seed=fract((seed.xxy+seed.yxx)*seed.zyx);
  vec2 local=fract(p)-.5-.54*(seed.xy-.5);
  local.y+=.13*sin(seconds*speed+seed.y*141.);
  local.x+=.021*cos(seconds*speed*2.+seed.x*100.);
  float radius=mix(.028,.131,seed.z);
  local/=radius;
  local.y*=.81;
  float edge=dot(local,local);
  float feather=clamp(max(pixel.x,pixel.y)/radius,.045,1.);
  float mask=(1.-smoothstep(1.-feather,1.+feather,edge))*smoothstep(.24,.83,seed.x);
  float light=1.-smoothstep(.01,.32+feather,length(local-vec2(-.32,.51)));
  return vec3(mask,mask*smoothstep(-.13,.9,-local.y),mask*light);
}
void main(){
  vec3 highlight=bead(surface*14.3,.74)+.69*bead(surface*31.6+3.8,1.2);
  vec2 edge=min(surface,dimensions-surface);
  float fade=smoothstep(.0,.055,min(edge.x,edge.y));
  gl_FragColor=vec4(dropColor*(.076+highlight.y*.77+highlight.z*1.53),amount*fade*min(.7,.37*highlight.x+.27*highlight.z));
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`

function makeField(){
  const g=new T.InstancedBufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute([-1,-1,0,1,-1,0,1,1,0,-1,1,0],3))
  g.setIndex([0,1,2,0,2,3])
  const seeds=new Float32Array(18000*4)
  let state=7919
  for(let i=0;i<seeds.length;i++){
    state=(Math.imul(state,1664525)+1013904223)>>>0
    seeds[i]=state/4294967296
  }
  g.setAttribute('seed',new T.InstancedBufferAttribute(seeds,4))
  return g
}

export function weatherOpening(course:Simulation['course'],d:number){
  if(course.tunnel(d))return [0,0]
  const limit=(sign:number)=>{
    for(let k=2;k<=38;k+=2)if(course.tunnel(d+k*sign))return (k-1)*sign
    return 40*sign
  }
  return [limit(-1),limit(1)]
}

// Local road sections over the two railway decks. Each band contains its
// longitudinal limits, signed centre and half-width in camera track space.
// Match the road offsets in cheongdam.ts and yeongjong.ts. Approximate
// their bends by the tangent across the 35 m precipitation radius.
function bridgeCover(c:Simulation['course'],d:number,y:number,pitch:number,
  deck:T.Vector4,road:T.Vector4,plane:T.Vector4){
  deck.set(0,0,0,0)
  road.set(0,0,0,0)
  const code=c.line?.code,dir=c.dir
  if(code!=='K7'&&code!=='Ke')return
  const span=code==='Ke'?yeongjongSpan(c):spans(c)[0]
  if(!span||d<span.a-100||d>span.b+100)return
  const start=dir===1?span.a:span.b
  const t=(d-start)*dir,sign=c.layoutSign(d),mid=gapAt(c,d)*.5
  function band(out:T.Vector4,a:number,b:number,w:number,offset:(m:number)=>number){
    const lo=(a-t)*dir,hi=(b-t)*dir
    out.set(Math.min(lo,hi),Math.max(lo,hi),sign*(mid+dir*offset(t)),w)
    return sign*(offset(t+1)-offset(t-1))*.5
  }
  if(code==='K7'){
    const end=(cheongdamRoofEnd(c,span)-start)*dir
    const slope=band(deck,0,end,5.6,()=>0)
    const side=band(road,100,850,11.7,m=>-3.7-1.5*T.MathUtils.smoothstep(m,300,800))
    plane.set(y+7.1,Math.tan(pitch),slope,side)
  }else{
    const length=span.b-span.a
    const slope=band(deck,0,length,16.4,m=>-55*T.MathUtils.smoothstep(m,3350,4370))
    // Only the elevated portion of the north carriageway crosses the tracks.
    const side=band(road,3930,length,5.15,m=>40.2-74*T.MathUtils.smoothstep(m,3640,4320))
    plane.set(y+8.5,Math.tan(pitch),slope,side)
  }
}

export class WeatherEffects{
  private seconds={value:0}
  private tint={value:new T.Color()}
  private dropColor={value:new T.Color()}
  private coaches=Array.from({length:12},()=>new T.Vector4())
  private direction=new T.Vector3()
  private right=new T.Vector3()
  private sky=new T.Mesh(new T.SphereGeometry(1,24,12),new T.ShaderMaterial({
    vertexShader:skyVertex,fragmentShader:skyFragment,transparent:true,depthWrite:false,side:T.BackSide,
    uniforms:{seconds:this.seconds,horizon:this.tint,cover:{value:0},textureStrength:{value:1}}
  }))
  private field=new T.Mesh(makeField(),new T.ShaderMaterial({
    vertexShader:dropsVertex,fragmentShader:dropsFragment,transparent:true,depthWrite:false,side:T.DoubleSide,
    uniforms:{seconds:this.seconds,dropColor:this.dropColor,snow:{value:0},amount:{value:1},speed:{value:0},
      track:{value:new T.Vector4()},platform:{value:new T.Vector3()},opening:{value:new T.Vector2()},
      deck:{value:new T.Vector4()},carriageway:{value:new T.Vector4()},deckPlane:{value:new T.Vector4()},
      coaches:{value:this.coaches},carCount:{value:0},halfCoach:{value:new T.Vector2()},roofY:{value:0}}
  }))
  private beads=new T.Mesh(new T.PlaneGeometry(1,1),new T.ShaderMaterial({
    vertexShader:glassVertex,fragmentShader:glassFragment,transparent:true,depthWrite:false,side:T.DoubleSide,
    uniforms:{seconds:this.seconds,dropColor:this.dropColor,amount:{value:1},dimensions:{value:new T.Vector2()}}
  }))
  private scene:T.Scene
  private kit?:Surfaces
  private groundCover={value:new T.Vector2()}
  private surfaces=new WeakSet<T.Material>()
  constructor(scene:T.Scene,kit?:Surfaces){
    this.kit=kit
    this.scene=scene
    this.sky.name='Weather sky'
    this.sky.layers.enable(mirrorLayer)
    this.field.name='Precipitation'
    this.beads.name='Window rain'
    this.sky.renderOrder=-100
    this.field.renderOrder=14
    this.beads.renderOrder=15
    for(const object of [this.sky,this.field,this.beads]){
      object.frustumCulled=false
      object.visible=false
      object.material.forceSinglePass=true
      scene.add(object)
    }
  }
  // Change albedo and microsurface roughness in the outdoor materials'
  // existing programs. Snow collects on upward-facing faces and in the
  // textured ballast. Rails and train surfaces keep their own materials.
  private surface(material:T.Material,weight:number){
    if(this.surfaces.has(material))return
    this.surfaces.add(material)
    const previous=material.onBeforeCompile
    const key=material.customProgramCacheKey()
    material.customProgramCacheKey=()=>key+'-weather-'+weight
    const cover=this.groundCover
    const track=this.field.material.uniforms
    material.onBeforeCompile=function(shader,renderer){
      previous.call(this,shader,renderer)
      shader.uniforms.precipitation=cover
      shader.uniforms.coverTrack=track.track
      shader.uniforms.coverRoof=track.platform
      shader.uniforms.deck=track.deck
      shader.uniforms.carriageway=track.carriageway
      shader.uniforms.deckPlane=track.deckPlane
      shader.fragmentShader=bridgeMask+'uniform vec2 precipitation; uniform vec4 coverTrack; uniform vec3 coverRoof;\n'+shader.fragmentShader
        .replace('#include <normal_fragment_maps>',`
        #include <normal_fragment_maps>
        if(precipitation.x+precipitation.y>0.){
          // Subtract the two world origins first. Preserve the local
          // fragment displacement even far from the Seoul map origin.
          vec3 displacement=vViewPosition*mat3(viewMatrix);
          vec2 delta=(cameraPosition.xz-coverTrack.xy)-displacement.xz;
          float offset=dot(delta,coverTrack.zw);
          float lateral=dot(delta,vec2(-coverTrack.w,coverTrack.z));
          float sheltered=smoothstep(coverRoof.x-2.,coverRoof.x,offset)*
            (1.-smoothstep(coverRoof.y,coverRoof.y+2.,offset))*(1.-smoothstep(coverRoof.z-1.,coverRoof.z+1.,abs(lateral)));
          if(belowRoad(offset,lateral,cameraPosition.y-displacement.y))sheltered=1.;
          float upward=smoothstep(.17,.96,(normal*mat3(viewMatrix)).y);
          float exposed=upward*(1.-sheltered)*${weight.toFixed(3)};
          #ifdef SEOUL_GROUND_WEATHER
            float dust=groundDust;
            float retention=snowRetention;
          #else
            // Use the ballast and stone texture already sampled by the
            // underlying material. Avoid periodic bands on large surfaces.
            float dust=clamp((diffuseColor.g-.14)*.24,-.045,.08);
            float retention=1.;
          #endif
          float wet=precipitation.x*exposed*clamp(.86+dust*1.7,.43,1.);
          float snowDepth=precipitation.y*retention*exposed*clamp(.65+dust*1.4+diffuseColor.g*.65,.25,.98);
          vec3 powder=vec3(.78,.83,.87)*(.84+.21*diffuseColor.g);
          diffuseColor.rgb=mix(diffuseColor.rgb*(1.-wet*.36),powder,snowDepth);
          roughnessFactor=mix(roughnessFactor,.22,wet);
        }
        `)
    }
    material.needsUpdate=true
  }
  update(frame:WeatherFrame){
    const {camera,train,sim,mode,weather,day,ambient,direct,fog,outside,station,eyeDistance:d}=frame
    const course=sim.course
    this.field.visible=this.sky.visible=this.beads.visible=false
    this.groundCover.value.set(0,0)
    const flying=mode==='drone'||mode==='free'
    if(outside<=0||!flying&&course.tunnel(d))return
    // RailWorld restores the base illumination each frame. Increase the
    // sky contribution in daylight, keeping the cab instruments emissive
    // and allowing the existing portal adaptation to finish gradually.
    if(day==='day'){
      const open=T.MathUtils.smoothstep(outside,.5,1)
      ambient.intensity*=1+.38*open
      direct.intensity*=1+.14*open
      this.scene.environmentIntensity*=1+.21*open
      this.scene.backgroundIntensity*=1+.9*open
      if(weather==='clear'){
        fog.color.lerp(daylightHaze,open)
        fog.density+=open*Math.max(0,.00104-fog.density)
      }
    }
    if(weather==='clear')return
    const mood=tints[weather]
    const sunlight=outside*(1-.48*station)
    this.tint.value.setHex(mood[day])
    this.seconds.value=sim.elapsed
    direct.intensity*=1-sunlight*(1-mood.sun)
    direct.color.lerp(this.tint.value,sunlight*.15)
    ambient.intensity*=1+sunlight*(mood.ambient-1)
    this.scene.environmentIntensity*=1-.16*sunlight
    fog.color.lerp(this.tint.value,outside)
    fog.density+=outside*Math.max(0,mood.fog-fog.density)
    this.sky.position.copy(camera.position)
    this.sky.visible=true
    const sky=this.sky.material.uniforms
    sky.cover.value=outside*(weather==='cloudy'?.89:1)
    sky.textureStrength.value=weather==='fog'?.16:weather==='cloudy'?1:.65
    if(weather!=='rain'&&weather!=='snow')return
    const snow=weather==='snow',p=course.frame(d),st=course.nearest(d)
    const [from,to]=weatherOpening(course,d)
    const field=this.field.material.uniforms
    this.field.visible=true
    this.field.geometry.instanceCount=snow?14500:18000
    this.dropColor.value.setHex(snow?0xecf4ff:0xa6bdcf).multiplyScalar(day==='night'?.48:day==='dusk'?.72:1.4)
    field.snow.value=snow?1:0
    field.amount.value=outside
    field.speed.value=sim.speed
    field.roofY.value=p.y+train.height
    field.track.value.set(p.x,p.z,p.dx,p.dz)
    field.opening.value.set(from,to)
    const deck=field.deck.value,road=field.carriageway.value
    bridgeCover(course,d,p.y,p.pitch,deck,road,field.deckPlane.value)
    field.platform.value.set(st.d-st.half-d,st.d+st.half-d,Math.max(8,(st.width??7)+3))
    field.halfCoach.value.set(train.length*.5+.28,train.width*.5+.154)
    this.groundCover.value.set(snow?0:outside,snow?outside:0)
    if(this.kit){
      if(this.kit.has('track-ballast'))this.surface(this.kit.material('track-ballast',true),.81)
      if(this.kit.has('ballast'))this.surface(this.kit.material('ballast',true),.79)
      if(this.kit.has('sleeper'))this.surface(this.kit.material('sleeper'),.66)
      if(this.kit.has('stone')){
        this.surface(this.kit.material('stone'),.7)
        this.surface(this.kit.material('stone',true),.7)
      }
      for(const o of this.scene.children)if(o.userData.skin instanceof T.MeshStandardMaterial)this.surface(o.userData.skin,.68)
    }
    field.carCount.value=Math.min(this.coaches.length,train.cars.length)
    let closest=train.cars[0],range=Infinity
    for(let i=0;i<field.carCount.value;i++){
      const car=train.cars[i],q=car.position
      const v=this.direction.set(0,0,-1).applyQuaternion(car.quaternion)
      this.coaches[i].set(q.x,q.z,v.x,v.z)
      const r=q.distanceToSquared(camera.position)
      if(r<range){range=r;closest=car}
    }
    if(flying||snow||station>.98||mode==='exterior'||mode==='front')return
    const sheltered=(band:T.Vector4)=>band.x<=0&&band.y>=0&&Math.abs(band.z)<band.w
    if(sheltered(deck)||sheltered(road))return
    const glass=this.beads.material.uniforms
    const cab=mode==='cab'
    const width=cab?train.width*.86:train.length-.92
    const height=cab?1.23:1.08
    const side=camera.getWorldDirection(this.direction).dot(this.right.set(1,0,0).applyQuaternion(closest.quaternion))>=0?1:-1
    this.beads.position.set(cab?0:side*(train.width*.5+.064),train.floor+1.39,cab?-train.length*.5-.095:0)
      .applyQuaternion(closest.quaternion).add(closest.position)
    this.beads.quaternion.copy(closest.quaternion)
    if(!cab)this.beads.rotateY(Math.PI*.5)
    this.beads.scale.set(width,height,1)
    this.beads.visible=true
    glass.dimensions.value.set(width,height)
    glass.amount.value=outside*(1-station)*(cab?1:1-sim.doors)
  }
  dispose(){
    for(const object of [this.sky,this.field,this.beads]){
      object.removeFromParent()
      object.geometry.dispose()
      object.material.dispose()
    }
  }
}
