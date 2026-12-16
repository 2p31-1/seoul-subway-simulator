import * as T from 'three'
import type {Weather} from '../seoul/environment.ts'
import {random,type Batch} from './geometry.ts'
import {canvasMap,type Surfaces,type LightMode} from './materials.ts'
import {drawStop} from './bus-shelter.ts'
import {drawRoadSign,roadDestination} from './road-signs.ts'

const decal=new T.PlaneGeometry(1,1)
export const marking=decal.clone().rotateX(-Math.PI/2)
const pools='Street lighting',panels='Street signage'
export const led='Street LEDs'
export const asphalt='Street paving',sidewalk='Sidewalk pavers',painted='Street markings'
const sheets=new WeakMap<Surfaces,SignSheet>()
// Also allow a strip of incoming cells while old stop and road signs retire.
const columns=8,rows=20

// Pool labels across streamed tiles. Store the atlas origin in instanceColor
// instead of constructing a separate material, texture and draw per sign.
class SignSheet{
  private slots=new Map<string,{n:number,refs:number}>()
  private free=Array.from({length:columns*rows},(_,i)=>columns*rows-1-i)
  private ctx:CanvasRenderingContext2D
  private map:T.CanvasTexture
  constructor(kit:Surfaces){
    this.map=kit.keep(canvasMap(columns*256,rows*64,()=>{}))
    this.ctx=this.map.image.getContext('2d')!
    const mat=new T.MeshStandardMaterial({map:this.map,roughness:.52,emissiveMap:this.map,emissive:0xffffff,emissiveIntensity:.12,alphaTest:.46})
    mat.customProgramCacheKey=()=>panels
    mat.onBeforeCompile=shader=>{
      shader.vertexShader=shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vMapUv=instanceColor.rg+(.026+.948*uv)/vec2(${columns}.,${rows}.);
        vEmissiveMapUv=vMapUv;
      `).replace('#include <color_vertex>','vColor=vec4(1.);')
    }
    kit.set(panels,mat)
  }
  acquire(key:string){
    const old=this.slots.get(key)
    if(old){old.refs++;return old.n}
    const n=this.free.pop()
    if(n===undefined)return -1
    const [type,name]=key.split('|')
    this.slots.set(key,{n,refs:1})
    const c=this.ctx
    c.save();c.translate(n%columns*256,Math.floor(n/columns)*64)
    c.textAlign='center'
    const text=(value:string,x:number,y:number,size:number,width:number)=>{
      c.font='bold '+size+'px Seoul,sans-serif';c.fillText(value,x,y,width)
    }
    if(type==='stop')drawStop(c,key)
    else if(type==='limit'||type==='bus'){
      c.clearRect(0,0,256,64)
      c.fillStyle='#f1f0e5'
      if(type==='limit'){
        text(name,128,49,48,165)
        c.strokeStyle='#f1f0e5';c.lineWidth=2.7
        c.beginPath();c.ellipse(128,32,111,28,0,0,Math.PI*2);c.stroke()
      }else text('버스전용',128,51,49,225)
    }else drawRoadSign(c,key)
    c.restore()
    this.map.needsUpdate=true
    return n
  }
  release(key:string){
    const slot=this.slots.get(key)
    if(!slot||--slot.refs>0)return
    this.slots.delete(key);this.free.push(slot.n)
  }
}
export class StreetSigns{
  private sheet:SignSheet
  private used=new Set<string>()
  constructor(kit:Surfaces){
    let sheet=sheets.get(kit)
    if(!sheet){sheet=new SignSheet(kit);sheets.set(kit,sheet)}
    this.sheet=sheet
  }
  private color(key:string){
    const n=this.sheet.acquire(key)
    if(n<0)return
    if(this.used.has(key))this.sheet.release(key)
    else this.used.add(key)
    return new T.Color(n%columns/columns,1-(1+Math.floor(n/columns))/rows,1)
  }
  surface(b:Batch,key:string,mat:T.Matrix4){
    const color=this.color(key)
    if(color)b.add(marking,panels,mat,color)
  }
  post(b:Batch,key:string,p:T.Vector3,yaw:number,w:number,h:number){
    const color=this.color(key)
    if(!color)return
    const mat=new T.Matrix4().makeRotationY(yaw)
    mat.scale(new T.Vector3(w,h,1))
    if(key.startsWith('speed|')){
      const offset=new T.Vector3(Math.sin(yaw),0,Math.cos(yaw)).multiplyScalar(.04)
      b.rod('base',p.clone().sub(offset),p.clone().add(offset),w*.495,0x61686a)
    }else b.block('base',p.x,p.y,p.z,w+.045,h+.04,.085,0x61686a,yaw)
    mat.setPosition(p.x+.049*Math.sin(yaw),p.y,p.z+.049*Math.cos(yaw))
    b.add(decal,panels,mat,color)
  }
  dispose(){for(const key of this.used)this.sheet.release(key);this.used.clear()}
}

// One repeating data map shared by asphalt, stripes and crossing symbols.
// R aggregate, G stains, B paint adhesion, A sealed cracks. All layers use
// map metres so a lane stripe and the road under it agree at every seam.
export function roadWearMap(){
  const size=512,mask=size-1,data=new Uint8Array(size*size*4)
  const rng=random(139001)
  function layer(scale:number){
    const n=size/scale,grid=Float32Array.from({length:n*n},rng)
    return (x:number,z:number)=>{
      const u=x/scale,v=z/scale,i=u|0,j=v|0
      const a=i+1===n?0:i+1,b=j+1===n?0:j+1
      const lo=grid[j*n+i]*(1-u+i)+grid[j*n+a]*(u-i)
      const hi=grid[b*n+i]*(1-u+i)+grid[b*n+a]*(u-i)
      return lo*(1-v+j)+hi*(v-j)
    }
  }
  const broad=layer(128),patch=layer(32),chips=layer(8),coarse=layer(2)
  for(let z=0;z<size;z++)for(let x=0;x<size;x++){
    const k=(z*size+x)*4,stone=coarse(x,z),spot=chips(x,z)
    data[k]=255*(rng()*.67+stone*.33)
    data[k+1]=255*(broad(x,z)*.5+patch(x,z)*.32+spot*.18)
    data[k+2]=255*(rng()*.36+spot*.3+stone*.34)
  }
  function tar(x:number,z:number,direction:number,length:number,radius:number){
    for(let i=0;i<length;i++){
      const a=direction+(rng()-.5)*.98
      x+=Math.cos(a);z+=Math.sin(a)
      const w=radius*(.84+.32*rng())
      for(let j=Math.floor(z-w);j<=z+w+1;j++)for(let u=Math.floor(x-w);u<=x+w+1;u++){
        const k=((j&mask)*size+(u&mask))*4+3
        const strength=Math.min(1,Math.max(0,w+.51-Math.hypot(x-u,z-j)))
        data[k]=Math.max(data[k],strength*255)
      }
      if(i%13===0)direction+=(rng()-.5)*.82
      if(radius>.92&&rng()<.024)tar(x,z,direction+1.13,13+rng()*37,.56)
    }
  }
  for(let n=0;n<14;n++)tar(rng()*size,rng()*size,rng()*Math.PI*2,32+rng()*117,.48+rng()*1.05)
  const map=new T.DataTexture(data,size,size)
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.minFilter=T.LinearMipmapLinearFilter;map.magFilter=T.LinearFilter
  map.generateMipmaps=true;map.anisotropy=4;map.needsUpdate=true
  return map
}

const rainfall=new WeakMap<Surfaces,{value:T.Vector2}>()
export function roadMaterials(kit:Surfaces){
  const map=kit.keep(roadWearMap()),rain={value:new T.Vector2()}
  rainfall.set(kit,rain)
  for(const kind of [asphalt,painted]){
    const paint=kind===painted
    const mat=new T.MeshStandardMaterial({map,roughness:paint?.66:.84})
    mat.customProgramCacheKey=()=>kind
    mat.onBeforeCompile=shader=>{
      shader.uniforms.roadRain=rain
      shader.vertexShader='varying vec4 roadLocal;\n'+shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vec2 extent=vec2(length(instanceMatrix[0].xyz),length(instanceMatrix[2].xyz));
        float w=extent.x-.62;
        roadLocal=${paint?`abs(extent.x-1.)<.001?vec4(0.,0.,1.,1.):vec4(position.xz*extent,extent*.5)`
          :`uv.x<0.?vec4(0.,1.,0.,0.):vec4(position.x*extent.x+w*.5,w/max(1.,floor(w/3.25+.5)),0.,0.)`};
        vMapUv=(modelMatrix*instanceMatrix*vec4(position,1.)).xz/7.68;
      `)
      shader.fragmentShader='uniform vec2 roadRain; varying vec4 roadLocal;\n'+shader.fragmentShader
        .replace('#include <map_fragment>',`
          vec4 pavement=texture2D(map,vMapUv);
          // Rotate the second, broader layer to break up repetition.
          float slow=texture2D(map,mat2(.231,.103,-.103,.231)*vMapUv).g;
          float grit=pavement.r-.5;
          float dirt=.62*pavement.g+.38*slow;
          float puddle=1.-smoothstep(.346,.468,dirt+.044*grit);
          float rainFilm=roadRain.x*(.52+.48*puddle);
        `)
        .replace('#include <color_fragment>',`
          #include <color_fragment>
          ${paint?`
            vec2 margin=roadLocal.zw-abs(roadLocal.xy);
            float edge=1.-smoothstep(.001,.033,min(margin.x,margin.y));
            float weak=pavement.b+.28*(.5-dirt)+.123*edge+.35*pavement.a;
            float damage=smoothstep(.623,.811,weak);
            // Keep distant stop bars readable after mip mapping.
            vec3 worn=diffuseColor.rgb*(.78+.31*(slow-.5)+.37*grit-.16*rainFilm);
            diffuseColor.rgb=mix(worn,vec3(.074,.069,.066),damage);
          `:`
            float lateral=abs(fract(roadLocal.x/roadLocal.y)-.5)*roadLocal.y;
            float tracks=1.-smoothstep(.11,.55,abs(lateral-.83+.046*grit));
            tracks*=1.-smoothstep(.19,1.25,fwidth(roadLocal.x));
            float stain=1.-smoothstep(.225,.391,dirt+.042*grit);
            float age=1.+.63*grit+.7*(dirt-.5)-.16*tracks-.31*stain-.38*pavement.a;
            diffuseColor.rgb*=vec3(.084,.082,.082)*max(.31,age)*(1.-.48*rainFilm);
          `}
        `)
        .replace('#include <roughnessmap_fragment>',`
          #include <roughnessmap_fragment>
          roughnessFactor=mix(roughnessFactor+.13*grit,.36-.21*puddle,roadRain.x);
        `)
        .replace('#include <lights_fragment_end>',`
          #include <lights_fragment_end>
          // The overcast sky contributes a broken reflection at grazing
          // angles. Headlights and street lamps keep their own geometry.
          float grazing=1.-abs(dot(normal,normalize(vViewPosition)));
          float sheen=grazing*grazing*puddle*rainFilm*roadRain.y;
          reflectedLight.indirectSpecular+=vec3(.066,.087,.115)*sheen;
        `)
    }
    kit.set(kind,mat)
  }
}

export function streetMaterials(kit:Surfaces){
  if(kit.has(asphalt))return
  roadMaterials(kit)
  const rng=random(37001)
  const pavers=kit.keep(canvasMap(512,512,c=>{
    c.fillStyle='#565458';c.fillRect(0,0,512,512)
    for(let i=0;i<16;i++)for(let j=0;j<8;j++){
      c.fillStyle=i===0||i===15?'#7a7b75':['#adaba5','#aeaca6','#a4a29d','#b9b5af'][rng()*4|0]
      c.fillRect(i*32,j*64,31,63)
      c.fillStyle='#faf5e720';c.fillRect(i*32,j*64,1,63)
    }
    const pixels=c.getImageData(0,0,512,512)
    for(let i=0;i<pixels.data.length;i+=4){
      const n=(rng()+rng()-1)*11
      for(let j=0;j<3;j++)pixels.data[i+j]+=n
    }
    c.putImageData(pixels,0,0)
  }))
  pavers.wrapS=pavers.wrapT=T.RepeatWrapping
  const tile=new T.MeshStandardMaterial({map:pavers,roughness:.89})
  tile.customProgramCacheKey=()=>sidewalk
  tile.onBeforeCompile=shader=>{
    shader.vertexShader=shader.vertexShader.replace('#include <uv_vertex>',`
      #include <uv_vertex>
      // Campus paths are cut into terrain triangles. Use one continuous
      // metre grid for all their faces, including the turn at a junction.
      vMapUv=uv.x<0. ? (modelMatrix*instanceMatrix*vec4(position,1.)).xz/3.2
        : (position.xz+.5)*vec2(length(instanceMatrix[0].xyz),length(instanceMatrix[2].xyz))/3.2;
    `)
  }
  kit.set(sidewalk,tile)
  const map=kit.keep(canvasMap(128,128,c=>{
    const g=c.createRadialGradient(64,64,0,64,64,64)
    g.addColorStop(0,'#fff3dd');g.addColorStop(.48,'#ffeac184');g.addColorStop(1,'#f1d69f00')
    c.fillStyle=g;c.fillRect(0,0,128,128)
  }))
  kit.set(pools,new T.MeshBasicMaterial({map,transparent:true,opacity:0,blending:T.AdditiveBlending,depthWrite:false}))
  kit.set(led,new T.MeshBasicMaterial({color:0xbfc3c0}))
}
export function streetLighting(kit:Surfaces,mode:LightMode,weather:Weather='clear'){
  const rain=rainfall.get(kit)
  rain?.value.set(Number(weather==='rain'),mode==='night'?.109:mode==='dusk'?.38:1)
  if(kit.has(led))kit.material(led).color.setScalar(mode==='night'?2.91:mode==='dusk'?1.42:.6)
  if(kit.has(pools)){
    const m=kit.material(pools)
    m.visible=mode!=='day'
    m.opacity=(mode==='night'?.106:.047)*(weather==='rain'?1.32:1)
  }
  if(kit.has(panels)){
    const m=kit.material(panels) as T.MeshStandardMaterial
    m.emissiveIntensity=mode==='night'?.38:mode==='dusk'?.26:.096
  }
}
// Headlamp pools share the time-of-day fade and radial falloff of the
// street luminaires. The material belongs to the route's surface kit.
export function roadLightMaterial(kit:Surfaces){
  streetMaterials(kit)
  return kit.material(pools)
}
export function lampPool(b:Batch,at:T.Vector3,rotation:T.Quaternion,width=10,length=14){
  b.add(marking,pools,new T.Matrix4().compose(at,rotation,new T.Vector3(width,1,length)),0xffffff)
}

type LampSite={
  at:(t:number,q:number,h:number)=>T.Vector3
  rot:T.Quaternion
  t:number;edge:number;outside:number;width:number;yaw:number
  roadName:string;english:string;atCrossing:boolean;speed:number;express:boolean
}
// Integrated triangular street-light arm and separate pedestrian-side tray.
// https://news.seoul.go.kr/gov/archives/539324
// Seoul public design certification 945. Dimensions and siting are estimates.
export function streetLamp(b:Batch,signs:StreetSigns,site:LampSite){
  const {at,rot,t,edge,outside,width,yaw,roadName,english,atCrossing,speed,express}=site
  const main=express||width>=12
  const top=atCrossing&&width>=10
  const h=express?9.35:main||top?8.64:6.98
  const steel=main?0x697278:0x939795
  const point=(offset:number,y:number)=>at(t,outside-offset,y)
  const arm=(a:number,y:number,q:number,h:number,r:number)=>
    b.rod('base',point(a,y),point(q,h),r,steel,r*2)
  const reach=outside-edge+(main?1.79:1.16)
  const block=(q:number,y:number,w:number,height:number,d:number,color:number,key='base')=>{
    const p=point(q,y)
    b.block(key,p.x,p.y,p.z,w,height,d,color,yaw)
  }
  const foot=express?.84:.09
  b.rod('base',point(0,foot),point(0,1.12),.161,0x465059)
  b.rod('base',point(0,1.12),point(0,h),.092,steel)
  block(0,foot+.068,.37,.14,.37,0x555a5d)
  block(0,1.09,.237,.084,.237,0xa7aeb0)
  // A strut ties the upper end of the pole to the cut-off lamp bracket.
  arm(0,h-.58,reach-.31,h-.78,.058)
  arm(0,h-.045,reach*.65,h-.71,.038)
  const tray=(q:number,y:number,w:number)=>{
    block(q,y,w,.154,w*.433,0x3b464e)
    block(q,y-.09,w*.83,.053,w*.352,0xfff4db,led)
  }
  tray(reach,h-.78,.94)
  if(main&&!express){
    arm(0,4.84,-1.15,5.07,.05)
    tray(-1.22,5.07,.63)
  }
  lampPool(b,point(reach,.079),rot)
  if(roadName){
    const size=top?3.36:2.36
    const height=top?1.09:.668
    const y=top?5.84:5.0
    const offset=top?outside-edge+2.08:size*.5+.29
    const panel=point(offset,y)
    const guide=top?roadDestination(roadName,panel.x,panel.z,yaw):''
    const bar=y+height/2+.128
    arm(0,bar,offset+size*.45,bar,.066)
    for(const s of [-1,1])block(offset+s*size*.31,bar-.089,.084,.15,.088,steel)
    signs.post(b,(top?'overhead':'street')+'|'+roadName+'|'+english+'|'+guide,panel,yaw+Math.PI,size,height)
  }
  if(speed)signs.post(b,'speed|'+speed,at(t-.12,outside,2.91),yaw+Math.PI,.68,.68)
}

// One footprint index for roadside planting, lamps, and building entrances.
// Its lifetime follows the 250 m street cells, including on line changes.
type Row=number[]
const roads=new WeakMap<Surfaces,Map<number,Set<Row>>>()
export function indexStreets(kit:Surfaces,rows:Row[],remove=false){
  let map=roads.get(kit)
  if(!map){map=new Map();roads.set(kit,map)}
  for(const row of rows){
    const [a,b,u,v,w]=row,r=w*.5+5
    for(let i=Math.floor((Math.min(a,u)-r)/40);i<=Math.floor((Math.max(a,u)+r)/40);i++){
      for(let j=Math.floor((Math.min(b,v)-r)/40);j<=Math.floor((Math.max(b,v)+r)/40);j++){
        const k=i*65536+j
        let bin=map.get(k)
        if(remove){
          bin?.delete(row)
          if(!bin?.size)map.delete(k)
        }else{
          if(!bin){bin=new Set();map.set(k,bin)}
          bin.add(row)
        }
      }
    }
  }
}
export function onStreet(kit:Surfaces,x:number,z:number,gap:number){
  const rows=roads.get(kit)?.get(Math.floor(x/40)*65536+Math.floor(z/40))
  if(!rows)return false
  for(const [a,b,c,d,w] of rows){
    const dx=c-a,dz=d-b
    const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
    if((x-a-t*dx)**2+(z-b-t*dz)**2<(w*.5+gap)**2)return true
  }
  return false
}
