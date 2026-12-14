import * as T from 'three'
import {unzip} from '../city.ts'
import {mix,smoothstep} from '../lines.ts'
import type {Course} from '../course.ts'
import {tree,type SeoulBlock} from './seoul-facades.ts'
import {Batch,random} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import type {Clearance} from './clearance.ts'

type Raster=Record<string,number[]>
type Sections=Record<string,number[][]>
type Surface=T.Mesh<T.PlaneGeometry,T.MeshStandardMaterial>
const size=4096
const key=(x:number,z:number)=>x+','+z
const read=async<T>(name:string):Promise<T>=>JSON.parse(new TextDecoder().decode(await unzip('/data/seoul-'+name+'.bin')))
let loaded:Promise<[Raster,[Sections,Sections],Raster,Sections]>|undefined
function street(b:Batch,row:number[],land:SeoulLand,envelope:Clearance,seed:()=>number){
  const [x,z,u,v,w,bridge]=row
  const a=land.ground(x,z),d=land.ground(u,v)
  const cx=(x+u)/2,cz=(z+v)/2
  const dx=u-x,dz=v-z,length=Math.hypot(dx,dz)
  if(length<1)return
  const yaw=Math.atan2(dx,dz),h=(a+d)/2+.11+(bridge?3.8:0)
  if(!bridge&&h<6&&land.water(cx,cz))return
  const value=envelope.floor(cx,cz,w,length,-yaw)
  if(value>h&&value<h+8.6)return
  const axis=new T.Vector3(dx,d-a,dz)
  const dir=axis.clone().normalize(),normal=new T.Vector3(dz/length,0,-dx/length)
  const at=(t:number,q:number,y:number)=>new T.Vector3(cx,h+y,cz).addScaledVector(dir,t).addScaledVector(normal,q)
  const paint=(lo:number,hi:number,q:number,y:number,width:number,depth:number,col:number)=>{
    b.rod('base',at(lo,q,y),at(hi,q,y),depth/2,col,width)
  }
  // Orient the pavement to the slope. The road surface spans the same
  // world coordinates as the satellite raster.
  const span=axis.length()/2+.43
  const block=(offset:number,y:number,width:number,height:number,color:number)=>{
    const p=at(-span,offset,y),q=at(span,offset,y)
    const rotation=new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(normal,new T.Vector3().crossVectors(dir,normal),dir))
    b.add(paving,'base',new T.Matrix4().compose(p.lerp(q,.5),rotation,new T.Vector3(width,height,span*2)),color)
  }
  block(0,-.28,w,.56,0x505355)
  if(bridge&&length>8){
    for(const side of [-1,1])block(side*(w/2-.2),.47,.32,.96,0x9c978d)
    b.block('cement',cx,h-5.62,cz,Math.max(2,w*.5),10.3,2.2,0x949086,yaw)
  }
  if(w<7)return
  for(const side of [-1,1]){
    block(side*w*.5,-.12,.62,.49,0xa9a6a0)
    paint(-span,span,side*(w*.5-.56),.04,.095,.09,0xe6e1d2)
    paint(-span,span,side*.09,.04,.09,.08,0xe6ae45)
    if(w>=11)for(let l=-span;l<span-2;l+=7)paint(l,l+2.96,side*w*.247,.06,.096,.095,0xe0ded2)
    if(!bridge&&h>6.5&&value===-Infinity&&seed()>.25){
      const p=at(0,side*(w/2+1.5),0)
      tree(b,p.x,p.y-.35,p.z,4.4+seed()*4.2,seed)
    }
    if(seed()<.54&&length>8){
      const bus=w>=12&&seed()<.12&&length>15
      const p=at((seed()-.5)*length*.65,side*(w*.5-1.74),0)
      const car=(offset:number,y:number,width:number,height:number,len:number,color:number)=>{
        b.block('paint',p.x+dx/length*offset*side,p.y+y,p.z+dz/length*offset*side,width,height,len,color,yaw)
      }
      const color=bus?(seed()<.5?0x2368bb:0x4a9f37):[0xc4c8c7,0xecebe6,0x32373c,0xee7928,0x202431][Math.floor(seed()*5)]
      car(0,.58,bus?2.45:1.84,.79,bus?10.94:4.38,color)
      car(-.18,bus?1.89:1.14,bus?2.38:1.64,bus?1.86:.57,bus?10.67:2.6,0x263746)
      car(-.18,bus?2.83:1.45,bus?2.44:1.5,.11,bus?10.75:2.22,bus?0xeaeae6:color)
      car(0,.16,bus?2.06:1.61,.25,bus?9.6:3.94,0x242323)
      if(bus)car(0,1.26,2.46,.56,10.87,color)
    }
  }
}
const paving=new T.BoxGeometry()

// Grid heights are projected into the same local metres as the track. Lower
// only the surface around the railway, leaving the rail profile untouched.
export class SeoulLand{
  private raster:Raster={}
  private yards:Sections={}
  private cover:Raster={}
  private roads:Sections={}
  private towers:Sections={}
  private grain?:T.Texture
  private skin=new Map<string,Surface>()
  private streets=new Map<string,Batch>()
  private cut=new Map<string,number>()
  private last=''
  private scene:T.Scene
  private c:Course
  private kit:Surfaces
  private envelope:Clearance
  constructor(scene:T.Scene,course:Course,kit:Surfaces,envelope:Clearance){
    this.scene=scene;this.c=course;this.kit=kit;this.envelope=envelope
  }
  async load(){
    const [raster,[roads,towers],cover,yards]=await (loaded??=Promise.all([read<Raster>('dem'),read<[Sections,Sections]>('streets'),read<Raster>('cover'),read<Sections>('yards')]))
    this.yards=yards
    this.cover=cover
    this.raster=raster;this.roads=roads;this.towers=towers
    const c=this.c
    // The 64 m elevation raster records the water surface (or the
    // bridge deck) at different heights along the same reach. Submerge
    // only water-classified cells inside a rendered river rectangle.
    for(const [a,z] of c.track.water??[]){
      const p=c.frame((a+z)/2)
      const bottom=Math.min(4.6,c.frame(a).y-4,c.frame(z).y-4)
      const length=(z-a)/2+500,range=Math.ceil(Math.hypot(1770,length)/64)
      const i=Math.round(p.x/64),j=Math.round(p.z/64)
      for(let u=i-range;u<=i+range;u++)for(let v=j-range;v<=j+range;v++){
        const x=u*64,y=v*64,dx=x-p.x,dz=y-p.z
        if(Math.abs(dx*p.dx+dz*p.dz)>length||Math.abs(dx*p.dz-dz*p.dx)>1760)continue
        if(!this.water(x,y)&&!(this.water(x-32,y)&&this.water(x+32,y)))continue
        this.cut.set(key(u,v),Math.min(this.raw(u,v),bottom))
      }
    }
    const yardRange=new Map<string,number>()
    const yongsan=c.stations.find(s=>s.stop.name==='용산')?.d
    for(let d=-128;d<c.length+128;d+=24){
      // A DEM triangle crossing the track behind a tunnel mouth can
      // hide the rails. Continue the terrain cut through the visible
      // portal throat, until the tunnel itself occludes the surface.
      const tunnel=c.tunnel(d)
      if(tunnel&&c.tunnel(d-360)&&c.tunnel(d+360))continue
      const p=c.frame(d)
      const river=c.track.water?.some(([a,b])=>a-42<d&&d<b+42)
      const range=2
      const i=Math.round(p.x/64),j=Math.round(p.z/64)
      const target=river?5:Math.min(p.y-2,c.surfaceLevel(d)-.6)
      for(let u=i-range;u<=i+range;u++)for(let v=j-range;v<=j+range;v++){
        const r=Math.hypot(p.x-u*64,p.z-v*64)
        if(r>130)continue
        const k=key(u,v)
        const raw=this.raw(u,v)
        const yard=yongsan!==undefined&&c.line.code.startsWith('K1')&&(d-yongsan)*c.dir>-740&&(d-yongsan)*c.dir<510
        if(yard){
          // Adjacent track samples share terrain vertices. The closest
          // sample controls the flat yard, including at oblique crossings.
          if(r<(yardRange.get(k)??Infinity)){
            this.cut.set(k,mix(p.y-.85,Math.min(p.y-.85,raw),smoothstep(65,130,r)))
            yardRange.set(k,r)
          }
        }else if(!yardRange.has(k)){
          this.cut.set(k,Math.min(raw,mix(target,raw,smoothstep(tunnel?95:66,130,r)),this.cut.get(k)??Infinity))
        }
      }
    }
  }
  // Keep simplified building rectangles out of the surface track footprint.
  onTrack(x:number,z:number,w:number,l:number,angle:number){
    const cs=Math.cos(angle),sn=Math.sin(angle)
    const radius=(w+l)*.5+14
    for(let i=Math.floor((x-radius)/250);i<=Math.floor((x+radius)/250);i++){
      for(let j=Math.floor((z-radius)/250);j<=Math.floor((z+radius)/250);j++){
        for(const [a,b,u,v] of this.yards[key(i,j)]??[]){
          const dx=(a+u)/2-x,dz=(b+v)/2-z
          if(Math.abs(dx*cs+dz*sn)<w/2+1.7&&Math.abs(dz*cs-dx*sn)<l/2+1.7)return true
        }
      }
    }
    return false
  }
  private formation(x:number,z:number){
    const {distance,height}=this.envelope.adjacent(x,z)
    const ground=this.ground(x,z)
    if(Math.abs(height-ground)>13||!/^K[1c-fhi]/.test(this.c.line.code))return ground
    return mix(height-.58,ground,smoothstep(23,58,distance))
  }
  // These tracks are scenery only. Player and traffic geometry use the route file.
  private sidetrack(b:Batch,row:number[]){
    const [x,z,u,v]=row,dx=u-x,dz=v-z
    const cx=(x+u)/2,cz=(z+v)/2,length=Math.hypot(dx,dz)
    if(length<.4||this.envelope.floor(cx,cz,5,length,-Math.atan2(dx,dz))!==-Infinity)return
    const y=this.formation(x,z),h=this.formation(u,v)
    if(Math.abs(y-h)>.18*length||Math.min(y,h)<6&&this.water(cx,cz))return
    const axis=new T.Vector3(dx,h-y,dz),span=axis.length()
    const dir=axis.normalize(),normal=new T.Vector3(dz/length,0,-dx/length)
    const rot=new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(normal,new T.Vector3().crossVectors(dir,normal),dir))
    const box=(material:string,t:number,q:number,level:number,w:number,height:number,l:number,color:number)=>{
      const p=new T.Vector3(cx,(y+h)*.5+level,cz).addScaledVector(dir,t).addScaledVector(normal,q)
      b.add(paving,material,new T.Matrix4().compose(p,rot,new T.Vector3(w,height,l)),color)
    }
    const depth=Math.max(0,(y+h)/2-this.ground(cx,cz))
    box('stone',0,0,.035-depth/2,3.85,.61+depth,span+.04,0x716962)
    // Contact wire and headspan. The two ends of every span share
    // the adjacent track elevation, even on sloped or curved sections.
    box('steel',0,0,5.19,.044,.044,span+.05,0x443d34)
    box('steel',0,0,5.98,.039,.042,span+.05,0x3a3734)
    const droppers=Math.ceil(span/5)
    for(let n=0;n<droppers;n++)box('steel',((n+.5)/droppers-.5)*span,0,5.58,.028,.79,.028,0x46443f)
    if(span>6){
      // Keep the mast itself clear of the railway the player follows.
      for(const side of [1,-1]){
        const q=side*2.32
        if(this.envelope.floor(x+normal.x*q,z+normal.z*q,.38,.38,0)!==-Infinity)continue
        box('base',-span/2,q,3.44,.21,6.52,.21,0x979a95)
        for(const level of [2.1,5.3,6.58])box('base',-span/2,q,level,.252,.092,.252,0x60605a)
        box('cement',-span/2,q,.73,.42,1.12,.42,0x938f84)
        box('base',-span/2,side*.95,6.62,3.03,.11,.11,0x999b94)
        box('rubber',-span/2,0,6.32,.134,.57,.14,0x50432f)
        box('steel',-span/2,0,5.65,.055,.95,.055,0x484542)
        box('steel',-span/2,side*.53,5.31,1.54,.06,.07,0x5c5a53)
        break
      }
    }
    for(const s of [-1,1]){
      box('steel',0,s*.751,.513,.088,.141,span+.04,0x714b39)
      box('steel',0,s*.751,.584,.069,.018,span+.04,0xb5aa98)
    }
    const count=Math.ceil(span/.71)
    for(let n=0;n<count;n++)box('sleeper',((n+.5)/count-.5)*span,0,.39,2.34,.13,.22,0x817669)
  }
  private type(x:number,z:number){
    const a=Math.floor(x/size),b=Math.floor(z/size)
    return this.cover[key(a,b)]?.[Math.floor((z-b*size)/32)*128+Math.floor((x-a*size)/32)]
  }
  water(x:number,z:number){return this.type(x,z)===1}
  private grove(b:Batch,i:number,j:number,seed:()=>number){
    for(let u=0;u<24;u++)for(let v=0;v<24;v++){
      const x=(i+(u+seed())/24)*250,z=(j+(v+seed())/24)*250
      if(this.type(x,z)!==2||this.envelope.floor(x,z,13,13,0)!==-Infinity)continue
      const y=this.ground(x,z)
      if(y<6)continue
      const height=6+seed()*7.2
      tree(b,x,y,z,height,seed,height*1.19,true)
      // Lower vegetation closes the gap below the crown on slopes and
      // breaks up the regular grid along the Han riverbanks.
      if(seed()<.43){
        const tx=x+seed()*6-3,tz=z+seed()*6-3
        tree(b,tx,this.ground(tx,tz),tz,2.4+seed()*2.9,seed,6.5,true)
      }
    }
  }
  private raw(i:number,j:number){
    const x=Math.floor(i/64),z=Math.floor(j/64)
    return this.raster[key(x,z)]?.[(j-z*64)*65+i-x*64]??0
  }
  private level(i:number,j:number){return this.cut.get(key(i,j))??this.raw(i,j)}
  ground(x:number,z:number){
    const i=Math.floor(x/64),j=Math.floor(z/64),u=x/64-i,v=z/64-j
    return mix(mix(this.level(i,j),this.level(i+1,j),u),mix(this.level(i,j+1),this.level(i+1,j+1),u),v)
  }
  private mesh(i:number,j:number){
    const geometry=new T.PlaneGeometry(size,size,128,128)
    geometry.rotateX(-Math.PI/2)
    const pos=geometry.attributes.position
    for(let n=0;n<pos.count;n++)pos.setY(n,this.ground((i+.5)*size+pos.getX(n),(j+.5)*size+pos.getZ(n)))
    geometry.computeVertexNormals()
    const material=new T.MeshStandardMaterial({color:0x556344,roughness:1})
    // Retain satellite colours at distance. Near the railway use two world
    // scales so the same tuft does not recur along a visible tile boundary.
    if(!this.grain){
      const grain=this.grain=this.kit.keep(new T.TextureLoader().load('/materials/sparse_grass_diff_1k.jpg'))
      grain.wrapS=grain.wrapT=T.RepeatWrapping
      grain.anisotropy=4
    }
    material.onBeforeCompile=shader=>{
      shader.uniforms.groundCover={value:this.grain}
      shader.vertexShader='varying vec2 terrainXZ;\n'+shader.vertexShader.replace('#include <begin_vertex>',
        '#include <begin_vertex>\nterrainXZ=(modelMatrix*vec4(position,1.)).xz;')
      shader.fragmentShader='uniform sampler2D groundCover; varying vec2 terrainXZ;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
        #include <map_fragment>
        vec3 grass=texture2D(groundCover,terrainXZ/5.8).rgb;
        vec3 broad=texture2D(groundCover,mat2(.8,.6,-.6,.8)*terrainXZ/27.).rgb;
        vec3 coarse=texture2D(groundCover,terrainXZ/94.).rgb;
        float pattern=clamp(1.+dot(grass*.48+broad*.32+coarse*.20-vec3(.38),vec3(1.5,2.75,.8)),.36,2.25);
        float nearGround=1.-smoothstep(45.,470.,length(vViewPosition));
        diffuseColor.rgb*=mix(vec3(1.),vec3(pattern)+.24*(grass-grass.g),nearGround);
      `)
    }
    const result=new T.Mesh(geometry,material)
    result.position.set((i+.5)*size,0,(j+.5)*size)
    result.receiveShadow=true
    const texture=new T.TextureLoader().load('/data/satellite/'+i+'_'+j+'.webp',()=>{
      if(!result.parent)return
      material.color.setScalar(.61)
      material.needsUpdate=true
    })
    texture.colorSpace=T.SRGBColorSpace
    texture.anisotropy=8;texture.offset.setScalar(1/386);texture.repeat.setScalar(384/386)
    material.map=texture
    this.scene.add(result)
    return result
  }
  skyline(b:Batch,x:number,z:number,tower:(row:SeoulBlock)=>void){
    const u=Math.floor(x/250),v=Math.floor(z/250)
    for(let i=u-9;i<=u+9;i++)for(let j=v-9;j<=v+9;j++){
      if(Math.max(Math.abs(i-u),Math.abs(j-v))>2){
        const seed=random(i*1943-j*2743)
        for(let a=0;a<12;a++)for(let d=0;d<12;d++){
          const tx=(i+(a+seed())/12)*250,tz=(j+(d+seed())/12)*250
          if(this.type(tx,tz)!==2)continue
          const y=this.ground(tx,tz)
          if(y<6)continue
          tree(b,tx,y,tz,10+seed()*7,seed,22+seed()*10,true)
        }
        for(const [x,z,a,d,w,bridge] of this.roads[key(i,j)]??[]){
          if(!bridge||w<7)continue
          const h=(this.ground(x,z)+this.ground(a,d))*.5+3
          const angle=Math.atan2(a-x,d-z)
          b.block('base',(x+a)/2,h,(z+d)/2,w,2.5,Math.hypot(a-x,d-z)+1,0x60665f,angle)
          b.block('base',x,h-6,z,w*.62,10,2.5,0x868278,angle)
        }
      }
      for(const [a,d,w,l,yaw,h] of this.towers[key(i,j)]??[]){
        tower([a,d,w,l,yaw,h])
      }
    }
  }
  update(x:number,z:number,active:boolean){
    const u=Math.floor(x/250),v=Math.floor(z/250),token=key(u,v)+active
    if(this.last===token)return
    this.last=token
    const keep=new Set<string>()
    if(active){
      for(let i=Math.floor((x-1880)/size);i<=Math.floor((x+1880)/size);i++)for(let j=Math.floor((z-1880)/size);j<=Math.floor((z+1880)/size);j++){
        const k=key(i,j)
        if(!this.raster[k])continue
        keep.add(k)
        if(!this.skin.has(k))this.skin.set(k,this.mesh(i,j))
      }
      for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++){
        const k=key(i,j)
        keep.add('r'+k)
        if(this.streets.has(k))continue
        const b=new Batch(this.c,this.kit,'Street '+k)
        const seed=random(i*7821+j*1309)
        this.grove(b,i,j,seed)
        for(const row of this.yards[k]??[])this.sidetrack(b,row)
        for(const row of this.roads[k]??[])street(b,row,this,this.envelope,seed)
        this.streets.set(k,b.finish());this.scene.add(b.group)
      }
    }
    for(const [k,m] of this.skin)if(!keep.has(k)){this.drop(m);this.skin.delete(k)}
    for(const [k,b] of this.streets)if(!keep.has('r'+k)){b.dispose();this.streets.delete(k)}
  }
  private drop(m:Surface){
    m.removeFromParent()
    m.geometry.dispose();m.material.map?.dispose();m.material.dispose()
  }
  dispose(){
    for(const m of this.skin.values())this.drop(m)
    for(const b of this.streets.values())b.dispose()
  }
}
