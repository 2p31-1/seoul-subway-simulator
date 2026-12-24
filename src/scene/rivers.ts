import * as T from 'three'
import {type Course} from '../course.ts'
import {Batch,PI,random} from './geometry.ts'
import {gapAt} from './way.ts'
import {gyeonganWater} from './gyeongan.ts'
import {Riverside,arakawa,riverData,waterLevel,hanLevel,hanWater,loadHanWater,seoulWater} from './riverside.ts'
import type {LightMode,Surfaces} from './materials.ts'

import {seoulBridge} from './seoul-bridges.ts'
import {magokBridge} from './magok.ts'
import {mirrorLayer} from './seoul-facades.ts'
import {spans} from './bridges.ts'

/** Bridge landmarks at surveyed river crossings. Members use a repeating
 * Warren truss module, sized to the real rail corridor in metres. */
function structure(c:Course,kit:Surfaces,start:number,end:number,truss:boolean){
  const b=new Batch(c,kit,'River crossing')
  if(c.line.code.startsWith('K')){
    const magok=c.line.code==='Ke'&&c.frame((start+end)/2).x>-25000
    const bridge=magok?magokBridge(b,start,end):seoulBridge(b,start,end)
    bridge.group.traverse(o=>o.layers.enable(mirrorLayer))
    return bridge
  }
  if(truss){
    const pitch=(end-start)/120
    const main=0xb8c9d1,trim=0x788a93
    const h=7.74,side=2.89
    for(let i=0;i<120;i++){
      const a=start+i*pitch,z=a+pitch,x=gapAt(c,a)
      const y0=i%2===0?.03:h,y1=i%2===0?h:.03
      for(const s of [-1,1]){
        const edge=s<0?-side:x+side
        const from=b.coord(a,edge,y0),to=b.coord(z,edge,y1)
        b.rod('paint',from,to,.181,main,.352)
        for(const k of [-1,1]){
          const col=edge+k*.205
          b.rod('paint',b.coord(a,col,y0),b.coord(z,col,y1),.203,trim,.069)
        }
        b.rod('paint',b.coord(a,edge,h),b.coord(z,edge,h),.247,main,.57)
        b.rod('paint',b.coord(a,edge,.37),b.coord(z,edge,.37),.376,main,.38)
        b.box('paint',a,edge,y0,.61,.87,1.24,trim)
        b.box('paint',a,edge-.01*s,y0,.617,.63,1.37,main)
        // Bolted joints, transverse cap plates and the inner chord lip
        // catch moving slivers of light along the otherwise flat members.
        b.box('steel',a,edge-.325*s,y0,.045,.57,1.2,0x8e9da4)
        for(const dy of [-.16,.16])for(let q=-2;q<=2;q++)
          b.box('paint',a+.218*q,edge-.361*s,y0+dy,.042,.063,.069,0xc7d1d9)
        b.rod('steel',b.coord(a,edge-.254*s,h-.205),b.coord(z,edge-.254*s,h-.205),.039,0x667483,.096)
        if(i%8===0){
          b.box('paint',a,edge,h*.5,.42,h,.46,main)
          b.box('base',a,edge,.65,.54,.43,.64,trim)
        }
        if(i%2===1)b.rod('steel',b.coord(a,edge,h),b.coord(z,s<0?x+side:-side,h),.089,0x70868a,.14)
      }
      b.rod('paint',b.coord(a,-side,h),b.coord(a,x+side,h),.18,main,.27)
      b.rod('steel',b.coord(a,-side,h-.2),b.coord(a,x+side,h-.2),.064,trim,.32)
      if(i%10===0){
        // Short transverse joints where an individual truss is supported.
        b.box('base',a,x*.5,-1.08,x+6.73,1.52,1.07,0x606468)
        const above=Math.max(1.5,c.frame(a).y-1.85)
        b.box('base',a,x*.5,-1.71-above*.5,x+3.7,above,2.1,0xaca59b)
      }
      if(i%3===0){
        b.rod('steel',b.coord(a,0,4.71),b.coord(a,0,h),.046,0x555a58)
        b.rod('steel',b.coord(a,x,4.71),b.coord(a,x,h),.046,0x555a58)
      }
    }
  }else{
    for(let d=start;d<end;d+=9){
      const x=gapAt(c,d)
      for(const left of [-2.72,x+2.72]){
        b.box('paint',d,left,.29,.36,1.06,9.09,0x5d7979)
        b.box('steel',d,left,.86,.45,.065,9.09,0x8b9c9f)
        for(const t of [-3,0,3])b.box('paint',d+t,left,.38,.41,1.1,.12,0x465554)
      }
    }
  }
  return b.finish()
}
const waterVertex=`
#include <fog_pars_vertex>
varying vec3 vPos;
void main(){
  vec4 p=modelMatrix*vec4(position,1.);
  vPos=p.xyz;
  vec4 mvPosition=viewMatrix*p;
  gl_Position=projectionMatrix*mvPosition;
  #include <fog_vertex>
}`
const waterPixel=`
#include <fog_pars_fragment>
varying vec3 vPos;
uniform float phase;
uniform vec3 tint;
uniform sampler2D reflectedCity;
uniform mat4 mirrorVP;
uniform float reflection;
uniform float mirrorLevel;
float randomWave(vec2 p){
  vec3 q=fract(p.xyx*vec3(.1031,.1030,.0973));
  q+=dot(q,q.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
float wavesAt(vec2 p){
  vec2 i=floor(p);
  vec2 f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(randomWave(i),randomWave(i+vec2(1,0)),f.x),
    mix(randomWave(i+vec2(0,1)),randomWave(i+vec2(1,1)),f.x),f.y);
}
void main(){
  vec3 eye=normalize(cameraPosition-vPos);
  float r=length(cameraPosition-vPos);
  vec2 xz=vPos.xz;
#ifdef SEOUL
  // Two crossing wave trains keep ripples short even looking along the wind.
  // Filter each scale before it gets smaller than a pixel near the horizon.
  vec2 p=mat2(.94,-.342,.342,.94)*xz;
  float footprint=length(fwidth(p));
  float chop=(wavesAt(p*vec2(2.1,5.4)+vec2(phase*.35,-phase*1.38))-.5)
    *(1.-smoothstep(.07,.55,footprint));
  float wave=(wavesAt(xz*vec2(1.6,.69)+vec2(-phase*.82,phase*.24))-.5)
    *(1.-smoothstep(.3,1.9,footprint));
  float swell=(wavesAt(p*vec2(.18,.43)+vec2(-phase*.12,phase*.33))-.5)
    *(1.-smoothstep(1.3,10.,footprint));
  // Long streaks of wind roughen a patch of water even when a single
  // pixel covers several metres. These also work without a mirror pass.
  float wind=(wavesAt(p*vec2(.016,.105)+vec2(.028,-.165)*phase)-.5)
    *(1.-smoothstep(9.,65.,footprint));
  float noise=chop*.49+wave*.46+swell*.29+wind*.17;
  float f=pow(1.-clamp(eye.y+noise*.32,0.,1.),4.);
  vec3 base=vec3(.039,.083,.091)*(1.+noise*.92);
  vec3 sky=mix(vec3(.19,.28,.38),vec3(.39,.47,.52),.5+.5*eye.x);
  vec3 light=mix(base,sky,f)*tint;
  if(reflection>0.){
    vec4 projected=mirrorVP*vec4(vPos,1.);
    vec2 uv=.5+.5*projected.xy/max(.001,projected.w);
    vec2 edge=min(uv,1.-uv);
    float mask=smoothstep(.0,.062,min(edge.x,edge.y))
      *(1.-smoothstep(.02,.5,abs(vPos.y-mirrorLevel)));
    // Larger vertical scattering than lateral drift preserves the spacing
    // of the piers and breaks the city lights into short, uneven streaks.
    vec2 ripple=vec2((wave-chop)*.008,noise*.075);
    vec2 spread=vec2(.001,.003+.012*abs(swell));
    vec3 city=texture2D(reflectedCity,uv+ripple).rgb*.5;
    city+=texture2D(reflectedCity,uv+ripple+spread).rgb*.25;
    city+=texture2D(reflectedCity,uv+ripple-spread).rgb*.25;
    light=mix(light,city*vec3(.68,.74,.78),reflection*mask*(.21+.68*f));
  }
  light*=1.+.43*noise;
#else
  vec2 p=mat2(.73,-.68,.68,.73)*xz;
  float a=wavesAt(p*vec2(.28,2.26)+vec2(phase*.37,-phase*.82));
  float b=wavesAt(p*vec2(1.2,6.2)+vec2(-phase*.31,phase*1.5));
  float footprint=length(fwidth(p));
  float swell=wavesAt(p*vec2(.058,.36)+vec2(-phase*.13,phase*.44));
  float noise=(a-.5)*.53*(1.-smoothstep(.3,2.,footprint))+(b-.5)*.28*(1.-smoothstep(.06,.47,footprint));
  noise+=(swell-.5)*.37*(1.-smoothstep(2.,13.,footprint));
  float dist=1.-smoothstep(60.,450.,r);
  float f=pow(1.-clamp(eye.y+noise*.41*dist,0.,1.),5.);
  vec3 base=vec3(.038,.078,.078)+vec3(noise*.073);
  vec3 sky=mix(vec3(.21,.28,.34),vec3(.48,.55,.59),.5+.5*eye.x);
  vec3 light=mix(base,sky,f)*(.86+noise*.41*dist);
  light+=pow(max(0.,noise+.599),18.)*vec3(.27,.31,.36)*dist;
  light*=.95+.40*noise;
  light=mix(light,vec3(.284,.39,.45),smoothstep(160.,1850.,r)*.64);
  light*=tint;
#endif
  gl_FragColor=vec4(light,1.);
  #include <fog_fragment>
}`
// A route may parallel the Han for kilometres without crossing it.
// Sample rays in the visible part of the water plane, so a train inland
// or facing away from the river doesn't trigger another render pass.
export function hanInView(camera:T.PerspectiveCamera){
  const eye=camera.position,h=eye.y-hanLevel
  if(h<=.05||eye.z< -6500||eye.z>9500||eye.x< -23000||eye.x>22000)return false
  const half=Math.tan(camera.fov*Math.PI/360)
  const ray=new T.Vector3()
  for(const y of [-.5,0,-.93,.55])for(const x of [0,-.78,.78]){
    ray.set(x*camera.aspect*half,y*half,-1).applyQuaternion(camera.quaternion)
    if(ray.y>=0)continue
    const distance=-h/ray.y
    if(distance<2300&&hanWater(eye.x+distance*ray.x,eye.z+distance*ray.z))return true
  }
  return false
}

export class Rivers{
  private material:T.ShaderMaterial
  private mapped?:Riverside
  private disposed=false
  private mirror?:T.WebGLRenderTarget
  private virtual=new T.PerspectiveCamera()
  private lastEye=new T.Vector3(Infinity,0,0)
  private lastView=new T.Quaternion()
  private mirrorHeight=0
  private mirroredAt=-1
  private haze=-1
  private mode?:LightMode
  private sections:[number,number][]=[]
  private meshes:T.Mesh[]=[]
  private channels:T.Mesh[]=[]
  private banks:Batch[]=[]
  private events:ReturnType<typeof spans>
  private current=new Map<number,Batch>();
  *solid(){for(const b of this.current.values())yield b.group}
  private c:Course
  private kit:Surfaces
  private scene:T.Scene
  constructor(c:Course,kit:Surfaces,scene:T.Scene){
    this.c=c;this.kit=kit;this.scene=scene;this.events=spans(c)
    const seoul=c.line.code.startsWith('K')
    this.material=new T.ShaderMaterial({vertexShader:waterVertex,fragmentShader:waterPixel,fog:seoul,defines:seoul?{SEOUL:1}:{},uniforms:{
      ...T.UniformsUtils.clone(T.UniformsLib.fog),
      phase:{value:0},tint:{value:new T.Color(0xffffff)},
      reflectedCity:{value:null},mirrorVP:{value:new T.Matrix4()},reflection:{value:0},mirrorLevel:{value:0}
    }})
    for(const [a,z] of c.track.water??[]){
      if(arakawa(c,(a+z)/2))continue
      this.sections.push([a,z])
      const p=c.frame((a+z)/2)
      const height=waterLevel(c,a,z)
      // The Magok approaches are viaducts over land. Extra padding would
      // carry the water surface back into the south portal cutting.
      const padding=c.line.code==='Ke'&&p.x>-25000?0:seoul?1100:0
      const water=new T.Mesh(new T.PlaneGeometry(seoul?3600:2160,z-a+padding),this.material)
      water.rotation.set(-PI/2,p.yaw,0,'YXZ')
      water.position.set(p.x,height,p.z)
      this.meshes.push(water);scene.add(water)
      const bank=new Batch(c,kit,'Embankments')
      if(seoul){this.banks.push(bank);continue}
      const rng=random(a)
      for(const o of [-1,1]){
        const x=p.x+p.dx*o*(z-a)/2,y=p.z+p.dz*o*(z-a)/2
        bank.block('base',x,height-.07,y,2160,1.4,4,0x757471,p.yaw)
        bank.block('base',x+p.dx*o*16,height-.31,y+p.dz*o*16,2050,1.65,30,0x777964,p.yaw)
        for(let side of [-1,1]){
          for(let t=18;t<334;t+=12){
            const xx=x-p.dz*t*side,yy=y+p.dx*t*side
            const heightOfTree=.75+rng()*2.4
            bank.block('base',xx,height+.51,yy,13,heightOfTree,6,0x3c5c3e,p.yaw)
          }
        }
      }
      for(const s of [-1,1]){
        const x=p.x-p.dz*s*427,zPos=p.z+p.dx*s*427
        bank.block('base',x,height+3.4,zPos,12,1.45,z-a+180,0x707472,p.yaw)
        for(let i=0;i<=z-a;i+=61){
          const dd=i-(z-a)*.5
          bank.block('base',x+p.dx*dd,height+1.65,zPos+p.dz*dd,8,4.1,3.7,0x80827f,p.yaw)
        }
      }
      this.banks.push(bank.finish());scene.add(bank.group)
    }
  }
  async load(){
    if(this.c.line.code.startsWith('K')){
      await loadHanWater()
      if(this.disposed)return
      // Reflection windows still refer to their respective bridge spans.
      // The water itself follows the mapped channel even on lines parallel
      // to the Han. Keep separate planes for the upper pools and the sea.
      for(const mesh of this.meshes)if(mesh.position.y===hanLevel)mesh.removeFromParent()
      this.channels=[seoulWater(false,this.material),seoulWater(true,this.material)]
      if(this.c.line.code==='Kk')this.channels.push(gyeonganWater(this.material))
      this.scene.add(...this.channels)
      return
    }
    if(this.c.line.code!=='T')return
    const [data,atlas]=await Promise.all([riverData(),new T.TextureLoader().loadAsync('/art/riverside-trees.png')])
    if(this.disposed){atlas.dispose();return}
    this.mapped=new Riverside(this.c,this.kit,this.material,data,atlas)
    this.scene.add(this.mapped.root)
  }
  update(d:number,time:number,mode:LightMode){
    // Low quality skips the reflection pass, including after a quality switch.
    this.material.uniforms.reflection.value=0
    this.mapped?.update(this.c.frame(d).x,mode==='day'?.9:mode==='dusk'?.36:.029)
    this.material.uniforms.phase.value=time%2056
    this.material.uniforms.tint.value.set(mode==='day'?0xe0efff:mode==='dusk'?0xc5a18e:0x223043)
    for(let i=0;i<this.meshes.length;i++){
      const [a,b]=this.sections[i]
      const visible=this.c.line.code.startsWith('K')?a<d+2160&&b>d-2160:a<d+360&&b>d-280
      this.meshes[i].visible=this.banks[i].group.visible=visible
    }
    this.events.forEach((q,i)=>{
      const shown=this.c.line.code.startsWith('K')?q.a<d+2160&&q.b>d-2160:
        q.a<d+(q.truss?830:475)&&q.b>d-(q.truss?670:335)
      if(shown&&!this.current.has(i)){
        const bridge=structure(this.c,this.kit,q.a,q.b,q.truss)
        this.current.set(i,bridge);this.scene.add(bridge.group)
      }else if(!shown&&this.current.has(i)){
        this.current.get(i)!.dispose();this.current.delete(i)
      }
    })
  }
  // Render the skyline and bridge from below the waterline. Reuse the
  // small view between updates, while the waves themselves move every frame.
  reflect(renderer:T.WebGLRenderer,camera:T.PerspectiveCamera,d:number,mode:LightMode){
    const uniforms=this.material.uniforms
    uniforms.reflection.value=0
    if(!this.c.line.code.startsWith('K'))return
    const i=this.sections.findIndex(([a,b])=>a-300<d&&b+300>d)
    const y=i<0?hanLevel:this.meshes[i].position.y
    if(camera.position.y<=y+.05)return
    const strength=i<0?0:Math.min(1,(d-this.sections[i][0]+300)/150,(this.sections[i][1]-d+300)/150)
    const shore=this.channels.length>0&&y===hanLevel&&strength<1&&hanInView(camera)
    if(!shore&&!strength)return
    uniforms.reflection.value=shore?1:strength
    uniforms.mirrorLevel.value=y
    const haze=this.scene.fog instanceof T.FogExp2?this.scene.fog.density:0
    const view=this.virtual,fov=Math.min(110,camera.fov+12)
    // Refresh even a stationary observer's view while boats move.
    const now=performance.now()
    if(now-this.mirroredAt<450&&this.haze===haze&&this.mode===mode&&this.mirrorHeight===y&&view.aspect===camera.aspect&&view.fov===fov&&
      camera.position.distanceToSquared(this.lastEye)<9&&
      camera.quaternion.angleTo(this.lastView)<.075)return
    this.mirroredAt=now
    this.mode=mode;this.mirrorHeight=y;this.haze=haze
    this.lastEye.copy(camera.position);this.lastView.copy(camera.quaternion)
    view.layers.set(mirrorLayer)
    view.fov=fov;view.aspect=camera.aspect
    view.near=.5;view.far=camera.far;view.updateProjectionMatrix()
    const axis=camera.getWorldDirection(new T.Vector3())
    axis.y=-axis.y
    view.up.set(0,1,0).applyQuaternion(camera.quaternion)
    view.up.x*=-1;view.up.z*=-1
    view.position.copy(camera.position);view.position.y=2*y-camera.position.y
    view.lookAt(axis.add(view.position));view.updateMatrixWorld()
    // Oblique near plane at the surface. Submerged footings would otherwise
    // occlude the above-water pier when the virtual eye passes underneath.
    const plane=new T.Plane(new T.Vector3(0,1,0),-y).applyMatrix4(view.matrixWorldInverse)
    const clip=new T.Vector4(plane.normal.x,plane.normal.y,plane.normal.z,plane.constant)
    const corner=new T.Vector4(Math.sign(clip.x),Math.sign(clip.y),1,1).applyMatrix4(view.projectionMatrixInverse)
    const scale=clip.dot(corner)
    if(scale>1e-5){
      clip.multiplyScalar(2/scale)
      const m=view.projectionMatrix.elements
      m[2]=clip.x;m[6]=clip.y;m[10]=clip.z+1;m[14]=clip.w
      view.projectionMatrixInverse.copy(view.projectionMatrix).invert()
    }
    uniforms.mirrorVP.value.multiplyMatrices(view.projectionMatrix,view.matrixWorldInverse)
    this.mirror??=new T.WebGLRenderTarget(480,256)
    uniforms.reflectedCity.value=this.mirror.texture
    for(const o of this.scene.children)if(o instanceof T.Light)o.layers.enable(mirrorLayer)
    const previous=renderer.getRenderTarget(),shadows=renderer.shadowMap.autoUpdate
    try{
      renderer.shadowMap.autoUpdate=false
      renderer.setRenderTarget(this.mirror)
      renderer.render(this.scene,view)
    }finally{
      renderer.setRenderTarget(previous)
      renderer.shadowMap.autoUpdate=shadows
    }
  }
  dispose(){
    this.disposed=true
    this.mirror?.dispose()
    this.mapped?.dispose()
    this.material.dispose()
    for(const water of this.channels){water.removeFromParent();water.geometry.dispose()}
    for(const water of this.meshes){water.removeFromParent();water.geometry.dispose()}
    for(const b of this.banks)b.dispose()
    for(const b of this.current.values())b.dispose()
    this.current.clear()
  }
}
