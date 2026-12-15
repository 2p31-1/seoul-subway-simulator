import * as T from 'three'
import type {LightMode} from './materials.ts'
import {skylineFog} from './seoul-landmarks.ts'
import {mirrorLayer} from './seoul-facades.ts'

// OSM centres in the route's east / south metre grid. The angle is from
// the east axis towards south. The rightmost flag keeps the detailed
// versions from SeoulBlocks within the existing 3.2 km horizon.
type Site=[string,number,number,number,number,boolean?]
const sites:Site[]=[
  ['lotte',11020,5933,-.395,20],
  ['namsan',904,1643,0,243],
  ['amore',-829,4129,.634,23],
  ['trade',7339,6179,-.4,28],
  ['asem',7238,5888,1.159,27],
  ['parnas',7361,6274,1.157,25],
  ['east',7215,5279,2.352,45],['west',7145,5270,2.349,46],['south',7186,5366,2.34,46],
  ['acro',5810,2333,.995,20],['acro',5781,2427,.986,20],
  ['d-tower',5856,2408,1.648,20],
  ['foret',5650,2241,2.935,20],['foret',5744,2276,.904,20],
  ['trimage1',5882,3041,-.545,20],['trimage2',5945,3067,.545,20],
  ['trimage3',5887,2967,.764,20],['trimage4',5957,2993,-.28,20],
  ['63',-3337,5122,-.67,26,true],
  ['parc1',-4487,4366,2.474,16,true],['parc2',-4432,4323,2.474,16,true],
  ['ifc1',-4590,4444,.907,16,true],['ifc2',-4702,4531,.914,16,true],
  ['ifc3',-4611,4546,2.468,16,true],['conrad',-4540,4509,.903,16,true],
  ['hotel1',-1504,3756,.223,16,true],['hotel2',-1425,3774,.223,16,true],
  ['hotel3',-1311,3798,.221,16,true],['sky',-1463,3769,.222,16,true],
  ['podium',-1377,3783,.221,16,true]
]
const key=(x:number,z:number)=>Math.round(x)*524288+Math.round(z)
const footprints=new Map(sites.map(([,x,z,,,far])=>[key(x,z),far?2:1]))

/** Skip an ordinary block only when a dedicated model replaces that footprint. */
export function seoulIcon(x:number,z:number,far=false){
  const id=footprints.get(key(x,z))
  return id===1||id===2&&far
}

// All towers share a single draw. Nightfall and the tile distance switch
// change only a uniform and the active index ranges, not the geometry.
export class SeoulIcons {
  private scene:T.Scene
  private ground?:(x:number,z:number)=>number
  private mesh?:T.Mesh<T.BufferGeometry,T.MeshBasicMaterial>
  private night={value:0}
  private starts:number[]=[]
  private indices=new Uint16Array()
  private active=new Uint8Array(sites.length)

  constructor(scene:T.Scene,ground?:(x:number,z:number)=>number){
    this.scene=scene
    this.ground=ground
  }
  private create(){
    const data=new Cluster()
    for(const site of sites){
      const [,x,z,,base]=site
      const sampled=this.ground?.(x,z)
      this.starts.push(data.indices.length)
      data.build(site,sampled!==undefined&&Number.isFinite(sampled)?sampled:base)
    }
    this.starts.push(data.indices.length)
    this.indices=new Uint16Array(data.indices)
    const geometry=data.finish()
    const material=new T.MeshBasicMaterial({side:T.DoubleSide,vertexColors:true})
    material.customProgramCacheKey=()=>'seoul-icons'
    material.onBeforeCompile=shader=>{
      shader.uniforms.iconNight=this.night
      shader.vertexShader=vertex+shader.vertexShader.replace('#include <color_vertex>',vertexColor)
      shader.fragmentShader=fragment+shader.fragmentShader
        .replace('#include <color_fragment>',glass)
        .replace('#include <fog_fragment>',skylineFog)
    }
    const mesh=this.mesh=new T.Mesh(geometry,material)
    mesh.name='Seoul landmarks'
    mesh.layers.enable(mirrorLayer)
    this.scene.add(mesh)
    return mesh
  }
  update(x:number,z:number,mode:LightMode,visible:boolean){
    this.night.value=mode==='day'?0:mode==='dusk'?.47:1
    let any=false,dirty=false
    for(let i=0;i<sites.length;i++){
      const [,u,v,,,far]=sites[i]
      const d2=(x-u)**2+(z-v)**2
      const on=visible&&d2<12500**2&&(!far||d2>=3200**2)
      if(on)any=true
      if(this.active[i]!==Number(on)){
        dirty=true
        this.active[i]=Number(on)
      }
    }
    if(!dirty)return
    if(!any){
      if(this.mesh)this.mesh.visible=false
      return
    }
    const mesh=this.mesh??this.create()
    mesh.visible=true
    const index=mesh.geometry.index!
    let count=0
    for(let i=0;i<sites.length;i++)if(this.active[i]){
      const slice=this.indices.subarray(this.starts[i],this.starts[i+1])
      index.array.set(slice,count)
      count+=slice.length
    }
    index.needsUpdate=true
    mesh.geometry.setDrawRange(0,count)
  }
  dispose(){
    if(!this.mesh)return
    this.scene.remove(this.mesh)
    this.mesh.geometry.dispose()
    this.mesh.material.dispose()
    this.mesh=undefined
    this.indices=new Uint16Array()
    this.starts=[]
    this.active.fill(0)
  }
}

const vertex=`
  uniform float iconNight;
  attribute vec3 afterDark;
  attribute vec3 pane;
  varying vec3 iconPane;
`
const vertexColor=`
  #include <color_vertex>
  vColor.rgb=mix(vColor.rgb,afterDark,iconNight);
  iconPane=pane;
`
const fragment=`
  uniform float iconNight;
  varying vec3 iconPane;
  float occupancy(vec2 cell){
    vec3 seed=fract(vec3(cell,cell.y)*.1031);
    seed+=dot(seed,seed.yzx+33.33);
    return fract((seed.x+seed.y)*seed.z);
  }
`
// Resolve individual panes, then groups of rooms and finally a single
// average as the camera recedes. No unfiltered, sub-pixel mullions.
const glass=`
  #include <color_fragment>
  if(iconPane.z>0.0){
    vec2 p=iconPane.xy;
    vec2 w=max(fwidth(p),vec2(.002));
    vec2 frame=abs(fract(p)-.5);
    vec2 inner=1.-smoothstep(vec2(.45,.34)-w*.5,vec2(.45,.34)+w*.5,frame);
    float visibility=1.-smoothstep(.55,1.55,max(w.x,w.y));
    float windowArea=mix(.61,inner.x*inner.y,visibility);
    diffuseColor.rgb*=.68+.41*windowArea;
    float lit=occupancy(floor(p));
    vec3 tint=mix(vec3(.7,.85,1.),vec3(1.,.72,.41),step(.88,lit));
    vec2 cluster=vec2(.22,.52);
    float occupied=occupancy(floor(p*cluster));
    float grouped=1.-smoothstep(.75,1.9,max(w.x*cluster.x,w.y*cluster.y));
    vec3 rooms=mix(vec3(.012,.018,.03),vec3(.67,.48,.29),smoothstep(.61,.99,occupied));
    vec3 farLight=mix(vec3(.112,.11,.103),rooms,grouped);
    vec3 light=mix(farLight,tint*smoothstep(.72,.79,lit)*lit,visibility);
    diffuseColor.rgb+=iconNight*iconPane.z*windowArea*light;
  }
`

// Local points are [east, south, height] before the building's yaw.
type Point=[number,number,number]
const color=new T.Color()
class Cluster {
  indices:number[]=[]
  private positions:number[]=[]
  private colors:number[]=[]
  private dark:number[]=[]
  private panes:number[]=[]
  private x=0
  private z=0
  private y=0
  private co=1
  private si=0

  build([name,x,z,yaw]:Site,ground:number){
    this.x=x;this.z=z;this.y=ground
    this.co=Math.cos(yaw);this.si=Math.sin(yaw)
    switch(name){
      case 'lotte':return this.lotte()
      case 'namsan':return this.namsan()
      case 'amore':return this.amore()
      case 'trade':return this.trade()
      case 'asem':return this.asem()
      case 'parnas':return this.parnas()
      case 'east':
      case 'west':
      case 'south':return this.ipark(name)
      case 'trimage1':
      case 'trimage2':
      case 'trimage3':
      case 'trimage4':return this.trimage(name)
      case 'foret':
      case 'd-tower':
      case 'acro':return this.forest(name)
      case 'hotel1':
      case 'hotel2':
      case 'hotel3':
      case 'podium':
      case 'sky':return this.hotel(name)
      default:return this.yeouido(name)
    }
  }
  finish(){
    const geo=new T.BufferGeometry()
    geo.setAttribute('position',new T.Float32BufferAttribute(this.positions,3))
    geo.setAttribute('color',new T.Float32BufferAttribute(this.colors,3))
    geo.setAttribute('afterDark',new T.Float32BufferAttribute(this.dark,3))
    geo.setAttribute('pane',new T.Float32BufferAttribute(this.panes,3))
    geo.setIndex(new T.BufferAttribute(new Uint16Array(this.indices.length),1).setUsage(T.DynamicDrawUsage))
    geo.computeBoundingSphere()
    return geo
  }
  private quad(a:Point,b:Point,c:Point,d:Point,day:number,night=0x192533,windows=0,offset=0){
    const start=this.positions.length/3
    const dx=b[0]-a[0],dz=b[1]-a[1],w=Math.hypot(dx,dz)
    const shine=w?.76+.24*(dx*this.co-dz*this.si)/w:1
    const rgb=color.setHex(day),r=rgb.r*shine,g=rgb.g*shine,bv=rgb.b*shine
    color.setHex(night)
    for(const p of [a,b,c,d]){
      const [x,z,y]=p
      this.positions.push(this.x+x*this.co-z*this.si,this.y+y,this.z+x*this.si+z*this.co)
      const shade=.82+.18*Math.min(1,Math.max(0,y/115))
      this.colors.push(r*shade,g*shade,bv*shade)
      this.dark.push(color.r,color.g,color.b)
      this.panes.push((offset+(p===b||p===c?w:0))/2.1,y/4.1,windows)
    }
    this.indices.push(start,start+1,start+2)
    if(c!==d)this.indices.push(start,start+2,start+3)
  }
  private shell(lower:Point[],upper:Point[],day:number,night?:number,windows=0,roof=false){
    let offset=0
    for(let i=0;i<lower.length;i++){
      const next=(i+1)%lower.length,a=lower[i],b=lower[next]
      this.quad(a,b,upper[next],upper[i],day,night,windows,offset)
      offset+=Math.hypot(b[0]-a[0],b[1]-a[1])
    }
    if(roof)for(let i=1;i<upper.length-1;i++)
      this.quad(upper[0],upper[i],upper[i+1],upper[i+1],0x90989c)
  }
  private box(x:number,z:number,w:number,d:number,low:number,high:number,day:number,night?:number,windows=0){
    const rect=(y:number):Point[]=>[[x-w/2,z-d/2,y],[x+w/2,z-d/2,y],[x+w/2,z+d/2,y],[x-w/2,z+d/2,y]]
    this.shell(rect(low),rect(high),day,night,windows,true)
  }
  private drum(low:number,high:number,r1:number,r2:number,day:number,night?:number,x=0,z=0,count=12){
    const ring=(r:number,y:number):Point[]=>Array.from({length:count},(_,i)=>{
      const a=2*Math.PI*i/count
      return [x+r*Math.cos(a),z+r*Math.sin(a),y]
    })
    this.shell(ring(r1,low),ring(r2,high),day,night,0,true)
  }
  // OSM 914963586 and the nested outlines at floors 42, 50, 79, 85,
  // 107, 118, 120, 123. The square plan rounds off and opens into two
  // thin shell walls above the observatory (ways 635073469–470).
  private lotte(){
    const segments=32
    const profile=(y:number,w:number,power:number):Point[]=>{
      const axis=(t:number)=>Math.sign(t)*Math.abs(t)**power*w*.5
      return Array.from({length:segments},(_,i)=>{
        const a=i*Math.PI*2/segments
        return [axis(Math.cos(a)),axis(Math.sin(a)),y]
      })
    }
    const rings:[number,number,number][]=[[-13,72,.5],[72,72,.51],[169,70,.55],[204,68,.57],[277,61,.65],
      [323,55,.72],[349,52,.76],[406,44,.86],[445,38,.9],[484,33,.96],[497,29,.99],[508,27,1]]
    let last=profile(...rings[0])
    for(const [y,w,k] of rings.slice(1)){
      const next=profile(y,w,k)
      this.shell(last,next,0x809db9,0x202c41,.59)
      for(const i of [4,12,20,28]){
        const edge=(p:Point,offset:number):Point=>[p[0]*1.004-p[1]*offset/w,p[1]*1.004+p[0]*offset/w,p[2]]
        const gap=i===4||i===20?3.4:1.3
        this.quad(edge(last[i],-gap),edge(last[i],gap),edge(next[i],gap),edge(next[i],-gap),
          gap>2?0x385672:0xdfe6e9,gap>2?0x192634:0x9fadb1)
      }
      last=next
    }
    for(const [y,w,k] of [rings[2],rings[4],rings[6],rings[7],rings[8],rings[10]]){
      for(const shift of [0,3.3,6.6]){
        const radius=(w+shift*.16)*1.011
        const a=profile(y-shift-1.5,radius,k),b=profile(y-shift,radius,k)
        for(let i=0;i<segments;i+=8)for(let j=-1;j<=0;j++){
          const u=(i+j+segments)%segments,v=(u+1)%segments
          this.quad(a[u],a[v],b[v],b[u],0x4a6277,0x766e5b)
        }
      }
    }
    this.drum(504,520,12.5,9.4,0x516374,0x958279)
    // The upper diamond lighting follows the curved glass, below the
    // two illuminated half crowns. Avoid flat, intersecting X decals.
    for(let i=0;i<4;i++)for(const sign of [-1,1]){
      const point=(t:number,s:number):Point=>{
        const theta=Math.PI*(i*.5+sign*t)+s*.029
        const r=20-6*t
        const axis=(v:number)=>Math.sign(v)*Math.abs(v)**(.9+.1*t)*r
        return [axis(Math.cos(theta)),axis(Math.sin(theta)),445+63*t]
      }
      for(let n=0;n<16;n++){
        const a=n/16,b=(n+1)/16
        this.quad(point(a,-1),point(a,1),point(b,1),point(b,-1),0xa6bacc,0xffce75)
      }
    }
    for(const side of [0,Math.PI]){
      const point=(u:number,y:number):Point=>{
        const t=(y-508)/47,theta=side+.79+(.025+.29*t)+u*(Math.PI-.05-.58*t)
        const r=13.8-2.4*t
        return [Math.cos(theta)*r,Math.sin(theta)*r,y]
      }
      for(let i=0;i<10;i++){
        const a=i/10,b=a+.022,c=(i+1)/10
        this.quad(point(a,508),point(b,508),point(b,555),point(a,555),0x8493a1,0xd9ad65)
        this.quad(point(b,508),point(c,508),point(c,555),point(b,555),0xb9cdd9,0xffde9c)
      }
    }
  }

  // YTN quotes 243 m terrain + 237 m tower. The DEM smooths the peak
  // and includes some of the structure, so keep the antenna at 480 m ASL.
  private namsan(){
    const foot=this.y-243
    this.y=243
    this.box(0,-5,59,40,Math.min(-12,foot-8),Math.max(10,foot+5),0x898886,0x925a3d,.52)
    // The two intermediate equipment platforms were removed in 2025.
    // https://inside.ytn.co.kr/news/view.php?id=876
    this.drum(-4,88,5.35,4.6,0xadaeaf,0x6387f4)
    this.drum(84,88,5,13,0x6c808b,0x39a8b6)
    for(const y of [88,93,98,103,108]){
      const r=y<100?13.3:y<107?10.5:8.7
      this.drum(y,y+3.6,r,r,0x324555,0x486983)
      this.drum(y+3.6,y+5,r+.27,r+.27,0xd2c6b5,y<100?0x6ce9f3:0xf4c47c)
    }
    this.drum(113,119,9,5.7,0xc9d4db,0xf4e0c4)
    // The adjacent mast is estimated from the aerial and YTN's south
    // elevation. Open truss legs avoid a solid red cone at close range.
    this.mast(0,119,237,5)
    this.mast(-76,-5,117,17)
  }
  private mast(x:number,base:number,tip:number,radius:number){
    this.drum(base,tip-10,1.3,.49,0x725f5d,0x4b302f,x,0,6)
    const radiusAt=(t:number)=>.54+(radius-.54)*(1-t)**(radius>6?4:1.1)
    for(let i=0;i<10;i++){
      const r=radiusAt(i/10),q=radiusAt((i+1)/10)
      const low=base+(tip-base)*i/10,high=base+(tip-base)*(i+1)/10
      const day=i%2?0xdfdcd6:0xa93f30,night=i%2?0x696260:0x9e2a20
      if(q<1.5){
        this.drum(low,high,r,q,day,night,x,0,6)
        continue
      }
      for(const side of [-1,1])for(const axis of [-1,1]){
        const corner=(u:number,v:number,y:number):Point=>axis<0?[x+u,v*side,y]:[x+v*side,u,y]
        const beam=(a:number,b:number,w:number)=>
          this.quad(corner(a-w,r,low),corner(a+w,r,low),corner(b+w,q,high),corner(b-w,q,high),day,night)
        for(const s of [-1,1]){
          beam(s*r,s*q,.46)
          beam(s*r,-s*q,.23)
        }
        this.quad(corner(-q,q,high),corner(q,q,high),corner(q,q,high-.8),corner(-q,q,high-.8),day,night)
      }
    }
    this.drum(tip-1.6,tip,.94,.91,0xb34336,0xff4139,x,0,6)
  }

  // Three open sky gardens and a central void at the Amorepacific HQ.
  private amore(){
    const side=(s:number,zSide:boolean,opening:number)=>{
      const wing=(u:number,w:number,low:number,high:number)=>{
        const p=zSide?[u,s*34,w,26]:[s*34,u,26,w]
        this.box(p[0],p[1],p[2],p[3],low,high,0xd7dadd,0x454b54,.83)
        const f=s*47.32
        for(let i=1;i<w/2.4;i++){
          const v=u-w*.5+i*2.4
          const point=(a:number,y:number):Point=>zSide?[v+a,f,y]:[f,v+a,y]
          this.quad(point(-.3,low),point(.3,low),point(.3,high),point(-.3,high),0xf5ede0,0x898785)
        }
      }
      const len=zSide?94:42
      if(!opening)return wing(0,len,-12,110)
      const w=(len-34)/2
      wing(0,len,-12,opening)
      for(const d of [-1,1])wing(d*(17+w*.5),w,opening,opening+25)
      wing(0,len,opening+25,110)
    }
    side(-1,true,48);side(1,true,17);side(1,false,76);side(-1,false,0)
    this.box(0,0,42,42,-10,13,0x555d58)
  }

  // COEX Trade Tower: a continuous west body with two rows of sloping
  // setbacks and an inset centre strip. OSM 74056379 / 637098865–871.
  private trade(){
    this.box(-17,0,28,42,-11,228,0x7f99b0,0x25344a,1)
    for(const s of [-1,1]){
      for(let i=0;i<4;i++){
        const x=-3+i*5.6,h=210-i*50,a=s*7,b=s*21
        const end=(u:number,y:number):Point[]=>[[u,a,y],[u+5.6,a,y-5.6],[u+5.6,b,y-5.6],[u,b,y]]
        this.shell(end(x,-10),end(x,h),0x93a9b8,0x25344a,.9,true)
        this.quad([x+5.72,a,h-55],[x+5.72,b,h-55],[x+5.72,b,h-5.6],[x+5.72,a,h-5.6],0xd9d9d3,0x677077)
      }
    }
    this.box(0,0,6,14,-12,228,0x526475,0x19232a,.66)
    this.box(11,0,16,14,-12,149,0x33465f,0x182736,.75)
    this.box(25,0,12,14,-12,64,0x54697f,0x121f33,.66)
    this.box(-16,0,20,25,228,229,0x494f57)
    this.drum(229,245,.95,.52,0xcb7567,0xff6050,-16,0,6)
  }
  private asem(){
    this.box(8,0,72,40,-12,168,0xb2bec8,0x283446,.87)
    const end=(y:number):Point[]=>[[-46,-17,y],[-34,-21,y],[-15,-21,y],[-15,21,y],[-34,21,y],[-46,17,y]]
    this.shell(end(8),end(171),0x5e7e9b,0x1b2d4d,.99,true)
    this.box(-37,0,18,22,-10,8,0x4d5360)
    this.box(12,0,64,32,168,176,0x4c6271)
    for(const s of [-1,1]){
      this.box(-15,s*20.8,2,1.8,6,166,0x525465,0x475665)
      this.box(11,s*20.3,48,1,153,161,0x61798d,0x465668,.97)
    }
  }
  private parnas(){
    const plan=(y:number):Point[]=>[[-29,20,y],[18,20,y],[29,4,y],[29,-20,y],[-21,-20,y],[-29,-9,y]]
    this.shell(plan(-12),plan(183),0x537791,0x203343,.66,true)
    this.box(29,-7,1,21,-10,87,0x487a87,0x152729,.65)
    this.box(29,-7,.88,22,172,181,0x284052,0x57493b)
  }
  // Samsung-dong I'Park. Three unequal wings on the same diagonal,
  // each capped by a lightweight, open lattice above the lift core.
  private ipark(name:string){
    const height=name==='west'?200:name==='east'?178:198
    const stone=0xe1e3df
    this.box(7,.5,23,36,-11,height-10,stone,0x26324a,.71)
    this.box(-12,-2,16,14,-11,height-22,0x7992a9,0x242d38,.57)
    this.box(16,-5,10,29,-11,height-16,0x8ba1b5,0x35425a,.63)
    for(const s of [-1,1]){
      const z=s*18.7+.5
      this.box(5,z,12,1,-10,height-23,0x65778c,0x1d293c,.71)
      this.box(0,z,1.8,1.8,-11,height-10,stone,0x404c59)
      this.box(7,s*10,2,2,height-10,height-1,stone,0x444955)
    }
    this.box(7,2,12,13,height-10,height-2,0xb7bac1,0x7a7987)
    for(let j=-3;j<=3;j++)this.box(7+j*3.3,0,1,24,height-1,height,stone,0xb1a591)
  }
  // Trimage. Keep the curved glazed river ends and the paired refuge
  // floor bands of the two front towers, ahead of the two back wings.
  private trimage(name:string){
    const first=name==='trimage1'||name==='trimage2'
    const h=name==='trimage1'?157:name==='trimage2'?154:name==='trimage3'?144:150
    const glass=0x486479,white=0xdbdfe0
    this.box(0,-3,first?39:34,18,-12,h-11,glass,0x1c2731,.61)
    this.box(0,6,23,17,-12,h,glass,0x222e3e,.61)
    for(const s of [-1,1]){
      this.box(s*11,6,2,18,-11,h,white,0x47536a)
      this.box(s*17,-5,2,18,-11,h-11,0x98a3a6,0x34475e)
    }
    if(!first)return
    const lip=(y:number):Point[]=>[[-9,14,y],[-8,16,y],[0,17.7,y],[8,16,y],[9,14,y]]
    this.shell(lip(-11),lip(h-7),glass,0x1b3043,.78)
    for(const y of [h*.24,h*.59,h-7]){
      this.box(0,6,24,18,y-2,y+1,white,0x727777)
      this.shell(lip(y-2),lip(y+1),white,0x727777)
    }
    this.box(0,7,20,20,h-7,h+3,0xcad0cc,0x807967)
  }
  private forest(name:string){
    if(name==='d-tower'){
      this.box(0,0,55,27,-12,157,0x8c9da5,0x1c2839,.72)
      this.box(0,0,56,28,92,95,0x283744,0xb28c60)
      for(const s of [-1,1])for(let j=0;j<17;j++){
        const x=j*3.1-25,z=13.8*s
        this.quad([x-1,z,95],[x,z,95],[x,z,157],[x-1,z,157],0xbcbdbe,0x4b535e)
      }
    }else if(name==='foret'){
      const side=this.x===5650?1:-1
      this.box(-4,-side,34,11,-14,156,0x395769,0x122137,.5)
      this.box(3,side*7,20,18,-14,162,0x44808d,0x203c4e,.57)
      this.box(10,0,10,25,-14,172,0x385f70,0x384253,.51)
      for(const s of [-1,1]){
        const wing=(y:number):Point[]=>[[5,0,y],[13,0,y],[21,s*14,y],[10,s*20,y]]
        this.shell(wing(-14),wing(159),0x508391,0x172e3f,.65,true)
      }
    }else{
      this.box(0,-10,50,14,-11,197,0xa3b4c1,0x354457,.64)
      this.box(0,6,16,22,-11,200,0xa8bacc,0x354457,.64)
      for(const s of [-1,1]){
        this.box(s*24,-10,1.4,15,-11,197,0xebe6df,0x7b7669)
        this.box(s*8,6,1.5,23,-11,200,0xebe6df,0x7b7669)
      }
      this.box(0,-10,51,16,99,104,0x486576,0xb28c60)
      this.box(0,7,18,22,99,104,0x486576,0xb28c60)
    }
  }
  private hotel(name:string){
    if(name==='sky')return this.box(0,0,44,23,110,130,0x83929d,0xae886c,.48)
    if(name==='podium')return this.box(0,0,71,34,-8,20,0x69625e)
    if(name==='hotel3'){
      this.box(0,0,67,34,-8,150,0x78889e,0x1f2e42,.78)
      for(let y=20;y<150;y+=17)this.box(0,0,68,35,y,y+1.75,0x415169,0x825e43)
    }else{
      const w=name==='hotel1'?41:34
      this.box(0,0,w,30,-8,140,0xbcafa0,0x483d3c,.9)
      for(const s of [-1,1])this.box(0,s*15,w*.42,2,-8,140,0x8292a2,0x212832,.8)
    }
  }
  private yeouido(name:string){
    if(name==='63'){
      const plan=(y:number,d:number):Point[]=>[[-31,-d,y],[31,-d,y],[31,d,y],[-31,d,y]]
      let prev=plan(-11,22)
      for(const y of [10,22,40,80,246]){
        const next=plan(y,14+7.5*Math.exp(-y*.034))
        this.shell(prev,next,0xe4aa5d,0x664426,.69)
        prev=next
      }
      this.box(0,0,61,28,246,252,0x855d3d,0xedb854)
    }else if(name==='parc1'||name==='parc2'){
      const height=name==='parc1'?322:256
      this.box(0,0,47,54,-12,height-4,0x9fb5c6,0x67758a,1.26)
      for(const s of [-1,1])for(const t of [-1,1])
        this.box(s*24,t*27.5,4,4,0,height,0xb12d20,0xd32941)
      for(let y=height-7;y>0;y-=54)this.box(0,0,51,58,y-2,y,0xb12d20,0xbc3244)
      this.box(0,0,29,34,height-4,height,0x755f55,0xff4357)
    }else if(name==='conrad'){
      this.box(0,0,71,52,-9,199,0x554e4e,0x302429,.56)
    }else{
      const [w,l,h]=name==='ifc1'?[59,33,185]:name==='ifc2'?[60,40,176]:[64,38,283]
      const plan=(y:number):Point[]=>[[-w/2,-l/2,y],[w/2,-l/2,y],[w/2,l/2,y],[-w/2,l/2,y]]
      const top=plan(h)
      top[0][2]-=10;top[1][2]-=10
      this.shell(plan(-12),top,0x7897aa,0x253448,.96,true)
      for(const s of [-1,1]){
        const point=(x:number,y:number):Point=>[x,s*(l/2+.11),y]
        const apex=point(4,h*.54)
        this.quad(point(-w*.48,h-11),point(w*.33,h-11),apex,apex,0xb4c4ca,0x7a879b,.85)
      }
    }
  }
}
