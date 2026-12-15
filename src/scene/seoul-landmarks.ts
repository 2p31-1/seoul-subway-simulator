import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {SeoulBlock} from './seoul-facades.ts'
import type {LightMode,Surfaces} from './materials.ts'

// Centres from the same OSM footprints as seoul-buildings.bin. Keep these
// independent of the track direction and the line that streams the tile.
export const estates=['대 림','동아그린','현대한강','북한강'] as const
const ichon=new Map<number,number>()
for(const [id,centres] of [
  [[-1950,4624],[-2012,4562],[-2076,4499],[-2124,4420]],
  [[-1705,4669],[-1736,4683],[-1745,4645],[-1796,4649],[-1783,4694],[-1741,4713]],
  [[-1834,4733],[-1768,4762],[-1684,4782],[-1616,4792]],
  [[-2139,4339],[-2144,4262]]
].entries())for(const [x,z] of centres)ichon.set(10000*x+z,id)
export function ichonEstate(x:number,z:number){
  if(x>=-1600||x<=-2160||z<=4200||z>=4810)return
  return ichon.get(10000*x+z)
}

// SeoulLand samples its 64 m DEM on a 4096 m / 128 mesh. Follow the two
// rendered triangles rather than the bilinear patch above/below their seam.
type Surface={ground:(x:number,z:number)=>number}
export function pavement(land:Surface,x:number,z:number){
  const u=Math.floor(x/32)*32,v=Math.floor(z/32)*32
  const a=(x-u)/32,b=(z-v)/32
  const p=land.ground(u+32,v),q=land.ground(u,v+32)
  return a+b<=1?land.ground(u,v)*(1-a-b)+p*a+q*b:
    land.ground(u+32,v+32)*(a+b-1)+p*(1-b)+q*(1-a)
}

// Include the riverfront apartment slabs as well as the office towers.
// A height cut alone leaves the 63 Building standing on an empty island.
export function onHorizon(x:number,z:number,height:number){
  return height>=110||height>=33&&x>=-5230&&x<=-3170&&z>=3950&&z<=5540
}

// Retain skyline contrast over the river in clear conditions. Preserve
// weather fog and fade before the far clip. Glass and exterior steel
// must recede together or the tower outlines float in mid-air.
export const skylineFog=`
  #if defined(USE_FOG) && defined(FOG_EXP2)
    float weatherHaze=smoothstep(.00105,.00165,fogDensity);
    float distanceFade=smoothstep(2700.,3360.,vFogDepth);
    float clear=(1.-max(weatherHaze,distanceFade))*smoothstep(130.,650.,vFogDepth);
    float density=fogDensity*(1.-.53*clear);
    float haze=1.-exp(-density*density*vFogDepth*vFogDepth);
    vec3 cloud=mix(fogColor,vec3(dot(fogColor,vec3(.25,.5,.25))),.39*clear);
    gl_FragColor.rgb=mix(gl_FragColor.rgb,cloud,haze);
  #else
    #include <fog_fragment>
  #endif
`
function finish(kit:Surfaces,lit:boolean){
  const key=lit?'Tower luminaires':'Tower cladding'
  if(!kit.has(key)){
    const mat=lit?new T.MeshBasicMaterial():new T.MeshStandardMaterial({roughness:.61})
    mat.customProgramCacheKey=()=> 'river-skyline'
    mat.onBeforeCompile=shader=>{shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)}
    kit.set(key,mat)
  }
  return key
}

const pad=new T.CylinderGeometry(1,1,1,24)
const plane=new T.BoxGeometry()
const gable=new T.ShapeGeometry(new T.Shape([new T.Vector2(-.5,0),new T.Vector2(.5,0),new T.Vector2(0,1)]))
export function towerType(x:number,z:number){
  if(x===-4487&&z===4366||x===-4432&&z===4323)return 'parc'
  if(x===-4590&&z===4444||x===-4702&&z===4531||x===-4611&&z===4546)return 'ifc'
  if(x===-4540&&z===4509)return 'conrad'
}

// OSM ways 454119919–921, 610238791 and 639333913. The hotel bridge's
// min_height is lost in buildings.bin. Retain the void under Sky Kingdom.
// Cladding rhythm estimated from https://sports.khan.co.kr/article/202503280921013
export function dragonCity(x:number,z:number){
  if(x===-1504&&z===3756||x===-1425&&z===3774)return 'fins'
  if(x===-1463&&z===3769)return 'bridge'
  if(x===-1311&&z===3798)return 'bands'
  if(x===-1377&&z===3783)return 'podium'
}
export function hotelTrim(b:Batch,row:SeoulBlock,ground:number){
  const [x,z,w,l,yaw,h]=row
  const part=dragonCity(x,z)
  const angle=yaw*.001,c=Math.cos(angle),s=Math.sin(angle)
  const box=(u:number,v:number,y:number,width:number,height:number,depth:number,color:number)=>
    b.block('base',x+c*u-s*v,ground+y,z+s*u+c*v,width,height,depth,color,-angle)
  const trim=0xe5dcca
  if(part==='bridge'){
    box(0,0,110.4,w+.6,.8,l+.5,0x4a5156)
    box(0,0,h-.28,w+.6,.56,l+.5,0x61696b)
  }
  for(const side of [-1,1]){
    const v=side*l/2
    if(part==='bands'){
      for(let i=1;i<20;i++){
        const width=w-13-(i%4===0?11:0)
        box((width-w)/2,v+side*.34,i*h/20,width,1.38,.88,0x23333c)
      }
      box(w/2-6,v,h/2,12,h,.6,0x49515a)
      for(let i=0;i<4;i++)box(w/2-1.6-2.9*i,v+side*.36,h/2,1.4,h-.8,.32,0x92a7b3)
    }else{
      const start=part==='bridge'?110:0
      const height=part==='bridge'?4:part==='podium'?7:h
      const bays=Math.round(w/3.9)
      for(let j=0;j<=bays;j++){
        const u=(j/bays-.5)*(w-1)
        box(u,v+side*.45,start+height/2,1,height,1.6,trim)
        if(part==='bridge')box(u,v+side*.45,h-2,1,4,1.6,trim)
      }
    }
  }
}

// OSM way 606419988, omitted by the extractor's 190 m limit. Local
// origin at the southwest corner. Two glazed wings flank the open deck.
// Heights and raked roof edges estimated from the architects' rail view
// https://www.spacea.com/renew/works_detail.html?idx=645
export function noryangjinMarket(b:Batch,ground:number,mode:LightMode){
  const yaw=Math.atan(.199),c=Math.cos(yaw),s=Math.sin(yaw)
  const at=(u:number,v:number,h:number)=>new T.Vector3(-3693.6+c*u+s*v,ground+h,5736.9-s*u+c*v)
  const box=(u:number,v:number,h:number,w:number,d:number,rise:number,color:number,key='base')=>{
    const p=at(u,v,h)
    b.block(key,p.x,p.y,p.z,w,rise,d,color,yaw)
  }
  const white=0xe0e1dc,slate=0x35464e
  const rim=(a:number,y:number,end:number,top:number,v:number,depth:number)=>{
    const q=new T.Quaternion().setFromEuler(new T.Euler(0,yaw,Math.atan2(top-y,end-a),'YXZ'))
    b.add(plane,'base',new T.Matrix4().compose(at((a+end)/2,v,(y+top)/2),q,
      new T.Vector3(Math.hypot(end-a,top-y)+.6,1.28,depth)),white)
  }
  for(const [a,end,front,back] of [[0,99.7,0,-51.9],[99.7,109,0,-42.7],[109,281.1,16.2,-42.7]]){
    const u=(a+end)/2,v=(front+back)/2,w=end-a,d=front-back
    box(u,v,1,w,d,32,slate)
    box(u,v,-3,w+.1,d+.55,19,0x9c9c96)
    for(const level of [7,12,17])box(u,v,level,w+.35,d+1.9,1.54,white)
    for(const side of [-1,1]){
      const z=v+side*d/2
      for(let j=a+2;j<end;j+=10)box(j,z,11.8,.74,1.18,10,white)
      box(u,z,9.8,w,.22,1.5,0x82a49f)
      for(let j=a+5;j<end-3;j+=8){
        box(j,z+side*.36,3.6,6,.31,4.8,0x465758)
        box(j,z+side*1.37,6.12,6.5,3.18,.27,0x83a4a8)
      }
      if(mode!=='day')box(u,z,15.8,w,.26,.18,0xffe0a6,'light')
    }
  }
  for(const [a,end,front,back,top] of [[7,94,0,-51.9,31],[186,277,16.2,-42.7,34]]){
    const u=(a+end)/2,v=(front+back)/2,w=end-a,d=front-back
    // Shear the glass to follow the sloping edge on both end walls.
    const envelope=new T.Matrix4().makeRotationY(yaw).setPosition(at(u-3.5,v,(top+17)/2))
    envelope.multiply(new T.Matrix4().set(w,7,0,0, 0,top-17,0,0, 0,0,d,0, 0,0,0,1))
    b.add(plane,'base',envelope,0x426373)
    box(u,v,top,w+.5,d+2,1.4,white)
    for(const side of [-1,1]){
      const z=v+side*d/2
      for(const level of [20,24.5,29]){
        const shift=7*(top-level)/(top-17)
        box(u-shift,z,level,w,.65,.52,slate)
        box(u+side*w/2-shift,v,level,.91,d,.52,slate)
      }
      for(let j=a-5;j<end-2;j+=3.7){
        const lo=17+Math.max(0,j+1-end+7)*(top-17)/7
        const hi=top-Math.max(0,a-j+1)*(top-17)/7
        box(j,z,(lo+hi)/2,1.5,1.13,hi-lo,0xa8ccc4)
      }
    }
    for(const edge of [a,end])for(const side of [-1,1]){
      rim(edge-7,17,edge,top,v+side*d/2,2)
    }
  }
}

// Keep the actual footprint and windows in the main mesh. Add the exposed
// red columns of Parc.1 and the lighter folded edges of IFC above it.
// https://rshp.com/projects/mixed-use/parc-1/
// https://www.youtube.com/watch?v=BL5W_VNoN0A&t=88s
export function officeCrown(b:Batch,row:SeoulBlock,base:number,mode:LightMode){
  const [x,z,w,l,yaw,height]=row
  const kind=towerType(x,z)
  if(!kind)return
  const edge=finish(b.kit,false),lit=finish(b.kit,mode!=='day')
  const top=base+height,ring=row[9]
  const parc=kind==='parc'
  const trim=parc?0xbb3c32:0x95acba
  const lamp=mode==='day'?trim:parc?0xfd6b46:0xb7d8f4
  if(ring)for(let i=0;i<ring.length;i+=2){
    const a=x+ring[i],d=z+ring[i+1],u=x+ring[(i+2)%ring.length],v=z+ring[(i+3)%ring.length]
    const span=Math.hypot(u-a,v-d),angle=-Math.atan2(v-d,u-a)
    if(parc&&span>20){
      b.block(lit,a,base+height*.5,d,2.95,height+2,2.95,lamp,angle)
      for(const fraction of [.32,.65,.94])b.block(edge,(a+u)*.5,base+height*fraction,(d+v)*.5,span,2.6,1.8,0x592d2b,angle)
    }else if(parc||span>19)b.block(edge,a,base+height*.5,d,parc?2.75:1.5,height+2,parc?2.75:1.5,trim,angle)
    b.block(lit,(a+u)*.5,top+.26,(d+v)*.5,span+.5,1.23,1.33,lamp,angle)
  }
  const angle=-yaw*.001
  b.block(edge,x,top-1,z,w*.67,3.7,l*.64,0x4a606e,angle)
  if(parc||height>250){
    b.block(edge,x,top+2.5,z,19,5,14,0x516272,angle)
    for(const sign of [-1,1]){
      const a=x+sign*Math.cos(angle)*8,d=z-sign*Math.sin(angle)*8
      b.block(edge,a,top+6.3,d,1,5,1,0x5b6373)
      b.block(lit,a,top+9,d,1.36,1.3,1.36,0xff4541)
    }
    b.add(pad,edge,new T.Matrix4().makeScale(15,1.8,15).setPosition(x,top+5,z),0x7d8b96)
  }
}

// The signed end walls and ridge roofs of the 1994 Daelim slabs.
// Roof form and rise from OSM ways 651844341–344.
export function ridgeRoof(b:Batch,row:SeoulBlock,top:number,color=0x354c4d,rise=2){
  const [x,z,w,l,yaw]=row
  const az=yaw*.001
  for(const sign of [-1,1]){
    const q=new T.Quaternion().setFromEuler(new T.Euler(sign*Math.atan2(rise,l*.5),-az,0,'YXZ'))
    const d=l*.25*sign
    b.add(plane,'base',new T.Matrix4().compose(
      new T.Vector3(x-d*Math.sin(az),top+rise*.5,z+d*Math.cos(az)),q,
      new T.Vector3(w+.74,.41,Math.hypot(l*.5,rise)+.47)),color)
    const g=sign*w*.5
    b.add(gable,'base',new T.Matrix4().makeRotationY(sign*Math.PI/2-az)
      .scale(new T.Vector3(l,rise,1)).setPosition(x+g*Math.cos(az),top,z+g*Math.sin(az)),0xf6f5ea)
  }
}

// OSM 1490558348–349 and 1505415011–018 only say building=yes.
// Estimate low rural forms from span, without assigning a business or
// assuming that a large floor area implies a tall office building.
export function yeoncheonForm(row:SeoulBlock){
  const [x,z,w,l,,height,use,floors,,outline]=row
  if(x<8200||x>8800||z< -56410||z> -55600||height||use||floors||outline)return
  if(w>=32||w>2*l)return {height:l>24?5.6:4.1,spans:Math.max(1,Math.round(l/16)),shed:true}
  return {height:w*l>420?5.9:3.5,spans:1,shed:false}
}
export function ruralRoof(b:Batch,row:SeoulBlock,top:number,spans:number,shed:boolean){
  const [x,z,w,l,yaw]=row
  const angle=yaw*.001,depth=l/spans
  const color=shed?(x%2?0x54768a:0x70827f):0x965844
  for(let i=0;i<spans;i++){
    const shift=(i+.5)*depth-l*.5
    const cx=x-shift*Math.sin(angle),cz=z+shift*Math.cos(angle)
    ridgeRoof(b,[cx,cz,w,depth,yaw,0],top,color,Math.min(2.4,depth*.13))
    if(!shed)continue
    for(const side of [-1,1]){
      const end=(w*.5+.12)*side
      const u=cx+end*Math.cos(angle),v=cz+end*Math.sin(angle)
      const gate=Math.min(5,depth*.56)
      b.block('base',u,top-2.35,v,.33,3.75,gate,0x677474,-angle)
      b.block('base',u,top-.5,v,1.55,.2,gate+.6,color,-angle)
    }
  }
}

// Oblique western view from the Han railway bridge. Cover the thin far
// road strips with the visible side girders, paired raking legs and lamps.
// OSM way 875036745 and https://futureheritage.seoul.go.kr/futureHeritageMeet/futureHeritage/view.do?htNo=306
export function wonhyo(b:Batch,mode:LightMode){
  const edge=finish(b.kit,false),lamp=finish(b.kit,mode!=='day')
  const a=-2434,z=4046,angle=-.579,dx=-Math.cos(angle),dz=-Math.sin(angle)
  const length=1070,spans=11,step=length/spans
  const at=(d:number,q:number,h:number)=>new T.Vector3(a+d*dx-q*dz,h,z+d*dz+q*dx)
  const line=(d:number,q:number,y:number,w:number,h:number,l:number,col:number,key=edge)=>{
    const p=at(d,q,y)
    b.block(key,p.x,p.y,p.z,w,h,l,col,-angle)
  }
  line(length/2,0,9.1,length,1.5,20,0x666f75)
  for(const side of [-1,1]){
    line(length/2,side*9.94,10,length,1.15,.27,0xb7b4a9)
    for(let i=0;i<spans;i++){
      const d=(i+.5)*step
      for(const s of [-1,1]){
        b.rod(edge,at(d+s*2,side*5.5,2.6),at(d+s*10,side*5.5,9),2.3,0xa8a7a0,4.8)
        const pole=d+s*step*.25
        line(pole,side*9.5,14,.28,9.1,.28,0x686f70)
        line(pole,side*8.29,18.7,.6,.49,2.96,0xffdb95,lamp)
      }
    }
  }
}
