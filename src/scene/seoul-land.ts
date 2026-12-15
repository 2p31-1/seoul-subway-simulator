import * as T from 'three'
import {coverAt,decodeCover,type Cover} from '../seoul/cover.ts'
import {fields,landMask,embankments} from './fields.ts'
import {farmStructures,jeongokLots,soilShade} from './farmland.ts'
import {pavement,ridgeRoof} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'
import {PowerLines} from './powerlines.ts'
import {prefs} from '../ui.ts'
import {RoadTraffic,type TrafficLane} from './road-traffic.ts'
import {RoadTile} from './seoul-roads.ts'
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
let loaded:Promise<[Raster,[Sections,Sections],Cover,Sections]>|undefined
const paving=new T.BoxGeometry()

// Grid heights are projected into the same local metres as the track. Lower
// only the surface around the railway, leaving the rail profile untouched.
export class SeoulLand{
  private power?:PowerLines
  private raster:Raster={}
  private yards:Sections={}
  private cover:Cover={}
  private roads:Sections={}
  private hamlet?:SeoulBlock[]
  private towers:Sections={}
  private grain?:T.Texture
  private skin=new Map<string,Surface>()
  private bunds=new Map<string,Batch>()
  private streets=new Map<string,Batch>()
  private decks=new Map<string,RoadTile>()
  private lanes=new Map<string,TrafficLane[]>()
  traffic?:RoadTraffic
  private support=new T.MeshStandardMaterial({color:0x68665b,roughness:1})
  private visibility=-1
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
    const [raster,[roads,towers],cover,yards]=await (loaded??=Promise.all([read<Raster>('dem'),read<[Sections,Sections]>('streets'),unzip('/data/seoul-cover.bin').then(decodeCover),read<Sections>('yards')]))
    this.traffic=new RoadTraffic(this.scene,this.kit)
    this.yards=yards
    this.cover=cover
    this.raster=raster;this.roads=roads;this.towers=towers
    const c=this.c
    this.power=new PowerLines(this.scene,this.c,this.kit,this,this.envelope)
    await this.power.load()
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
    const portals=c.track.zones.filter((zone,i,zones)=>i>0&&zone[1]!==zones[i-1][1]).map(([d])=>d)
    for(let d=-128;d<c.length+128;d+=24){
      // A DEM triangle crossing the track behind a tunnel mouth can
      // hide the rails. Continue the terrain cut through the visible
      // portal throat, until the tunnel itself occludes the surface.
      const tunnel=c.tunnel(d)
      // Testing just two points misses short stretches of daylight
      // between adjoining cuts, for example south of Gimyujeong.
      if(tunnel&&!portals.some(p=>Math.abs(p-d)<480))continue
      const p=c.frame(d)
      const river=c.track.water?.some(([a,b])=>a-42<d&&d<b+42)
      const range=2
      const i=Math.round(p.x/64),j=Math.round(p.z/64)
      const first=c.before(d)
      const plain=c.line.code.startsWith('K1')&&(first.stop.name==='연천'||c.stations[first.index+1].stop.name==='연천')
      const target=river?5:plain?p.y-2.1:Math.min(p.y-2,c.surfaceLevel(d)-.6)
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
    if(this.c.line.code==='K9'){
      // Local coordinates along the depot throat. Gaehwa supplies the graded yard.
      const dx=cx+16016,dz=cz+1380.1
      const along=-.940686*dx+.339278*dz,across=-.339278*dx-.940686*dz
      if(along>-155&&along<560&&across>-24&&across<133)return
    }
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
    return coverAt(this.cover,x,z)
  }
  water(x:number,z:number){return this.type(x,z)===1}
  private grove(b:Batch,i:number,j:number,seed:()=>number){
    // Mixed bare ground and scrub between the mapped field edges and
    // village. Cluster the low brush along ditches, clear of the houses.
    if(i>=29&&i<=33&&j>=-210&&j<=-207){
      const lots=this.hamlet??=jeongokLots(this.cover,this.roads)
      for(let u=0;u<24;u++)for(let v=0;v<24;v++){
        const x=(i+(u+seed())/24)*250,z=(j+(v+seed())/24)*250
        const band=Math.sin((x-z*.16)*.092)+Math.sin(z*.17)*.31
        if(band<.79||seed()<.41||this.type(x,z)!==0||onStreet(this.kit,x,z,6))continue
        if(this.envelope.floor(x,z,16,16,0)!==-Infinity||this.onTrack(x,z,14,14,0))continue
        if(lots.some(([a,c])=>Math.abs(a-x)<17&&Math.abs(c-z)<17)||Math.hypot(x-7648,z+51480)<66)continue
        for(let k=-1;k<=1;k++){
          const tx=x+seed()*3-1.5,tz=z+3.1*k
          const height=seed()<.14?4.8+seed()*4:1.6+seed()*2.4
          tree(b,tx,pavement(this,tx,tz),tz,height,seed,3.7+seed()*3,true)
        }
        soilShade(b,this,x,pavement(this,x,z),z,8)
      }
    }
    for(let u=0;u<24;u++)for(let v=0;v<24;v++){
      const x=(i+(u+seed())/24)*250,z=(j+(v+seed())/24)*250
      const kind=this.type(x,z)
      if(kind!==2&&kind!==4||this.envelope.floor(x,z,13,13,0)!==-Infinity)continue
      const y=pavement(this,x,z)
      if(y<6)continue
      if(kind===4){
        if(seed()<.37&&this.type(x+8,z-11)!==0){
          for(let n=0;n<3;n++){
            const tx=x+seed()*7-3.5,tz=z+seed()*6-3
            tree(b,tx,pavement(this,tx,tz),tz,1.3+seed()*2,seed,3+seed()*3,true)
          }
          if(!onStreet(this.kit,x,z,4))soilShade(b,this,x,y,z,7)
        }
        continue
      }
      const cluster=.5+.24*Math.sin(x*.047+z*.012)+.26*Math.sin(z*.08-x*.026)
      const height=5.8+seed()*5.3+4.1*cluster
      tree(b,x,y,z,height,seed,height*(.83+seed()*.41),true)
      if(!onStreet(this.kit,x,z,4))soilShade(b,this,x,y,z,height*1.05)
      // Lower vegetation closes the gap below the crown on slopes and
      // breaks up the regular grid along the Han riverbanks.
      if(seed()<.43){
        const tx=x+seed()*6-3,tz=z+seed()*6-3
        tree(b,tx,pavement(this,tx,tz),tz,2.4+seed()*2.9,seed,6.5,true)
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
    const mask=landMask(this.cover,i,j)
    material.onBeforeCompile=shader=>{
      shader.uniforms.landUse={value:mask}
      shader.uniforms.groundCover={value:this.grain}
      shader.vertexShader='varying vec2 terrainXZ,terrainUV;\n'+shader.vertexShader.replace('#include <begin_vertex>',
        '#include <begin_vertex>\nterrainUV=position.xz/4096.+.5;terrainXZ=(modelMatrix*vec4(position,1.)).xz;')
      shader.fragmentShader='uniform sampler2D groundCover,landUse; varying vec2 terrainXZ,terrainUV;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
        #include <map_fragment>
        vec3 grass=texture2D(groundCover,terrainXZ/5.8).rgb;
        vec3 broad=texture2D(groundCover,mat2(.8,.6,-.6,.8)*terrainXZ/15.7).rgb;
        vec3 coarse=texture2D(groundCover,terrainXZ/74.2).rgb;
        ${fields}
      `)
    }
    const result=new T.Mesh(geometry,material)
    result.position.set((i+.5)*size,0,(j+.5)*size)
    result.receiveShadow=true
    result.userData.mask=mask
    result.userData.skin=material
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
  skyline(b:Batch,roads:Batch,x:number,z:number,tower:(row:SeoulBlock)=>void){
    const u=Math.floor(x/250),v=Math.floor(z/250)
    // OSM has just one building in this area. Keep the low-rise infill
    // independent of which 250 m road tiles are currently resident.
    if(Math.abs(x-7900)<2100&&Math.abs(z+51800)<2100){
      for(const row of this.hamlet??=jeongokLots(this.cover,this.roads)){
        const [tx,tz,w,l,yaw]=row
        if(this.envelope.floor(tx,tz,w,l,yaw*.001)!==-Infinity||this.onTrack(tx,tz,w,l,yaw*.001))continue
        tower(row)
        const seed=random(tx*9183+tz)
        const ground=this.ground(tx,tz)
        if(row[5]<=5&&seed()<.76)ridgeRoof(b,row,ground+row[5])
        soilShade(b,this,tx,pavement(this,tx,tz),tz,Math.max(w,l)*1.73)
        for(const side of [-1,1]){
          const a=yaw*.001,offset=w*.5+3,dx=offset*side
          const px=tx+dx*Math.cos(a),pz=tz+dx*Math.sin(a)
          if(this.type(px,pz)!==0||this.envelope.floor(px,pz,9,9,0)!==-Infinity)continue
          const y=pavement(this,px,pz)
          if(seed()<.68)b.block('base',px,y-.24,pz,.21,2.6,l+2,0x9e998a,-a)
          for(let i=0;i<3;i++){
            const d=(i-1+seed()*.4)*l*.43
            const x=px-d*Math.sin(a),z=pz+d*Math.cos(a)
            const h=i===1?4+seed()*6:1.9+seed()*2.6
            tree(b,x,pavement(this,x,z),z,h,seed,h*.64+2.5,true)
          }
        }
      }
    }
    for(let i=u-9;i<=u+9;i++)for(let j=v-9;j<=v+9;j++){
      if(Math.max(Math.abs(i-u),Math.abs(j-v))>2){
        const seed=random(i*1943-j*2743)
        for(let a=0;a<12;a++)for(let d=0;d<12;d++){
          const tx=(i+(a+seed())/12)*250,tz=(j+(d+seed())/12)*250
          if(this.type(tx,tz)!==2)continue
          const y=pavement(this,tx,tz)
          if(y<6)continue
          tree(b,tx,y,tz,9+seed()*7,seed,16+seed()*8,true)
        }
        for(const [x,z,a,d,w,bridge] of this.roads[key(i,j)]??[]){
          if(!bridge||w<7)continue
          const h=(this.ground(x,z)+this.ground(a,d))*.5+3
          const angle=Math.atan2(a-x,d-z)
          roads.block('base',(x+a)/2,h,(z+d)/2,w,2.5,Math.hypot(a-x,d-z)+1,0x60665f,angle)
          roads.block('base',x,h-6,z,w*.62,10,2.5,0x868278,angle)
        }
      }
      for(const [a,d,w,l,yaw,h] of this.towers[key(i,j)]??[]){
        tower([a,d,w,l,yaw,h])
      }
    }
  }
  update(x:number,z:number,active:boolean,time:number){
    const u=Math.floor(x/250),v=Math.floor(z/250),token=key(u,v)+active
    const changed=token!==this.last
    if(changed){
      this.stream(x,z,active,u,v)
      this.last=token
    }
    const {terrain,roads,cars}=prefs
    const flags=Number(terrain)+2*Number(roads)+4*Number(cars)
    if(changed||this.visibility!==flags){
      this.visibility=flags
      this.kit.material('Seoul foliage').visible=terrain
      for(const b of this.bunds.values())b.group.visible=terrain
      for(const m of this.skin.values())m.material=terrain?m.userData.skin:this.support
      for(const tile of this.decks.values()){
        tile.street.group.visible=roads
        // Even with fixtures hidden, cars need a surface below their wheels.
        tile.pavement.group.visible=roads||cars
      }
    }
    this.power?.update(x,z,active&&terrain)
    this.traffic?.update(x,z,time,active&&cars,this.lanes.values(),changed)
  }
  private stream(x:number,z:number,active:boolean,u:number,v:number){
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
        for(const row of this.yards[k]??[])this.sidetrack(b,row)
        const deck=new RoadTile(b,this.roads[k]??[],this,this.envelope,this.scene)
        const banks=new Batch(this.c,this.kit,'Fields '+k)
        this.grove(banks,i,j,seed)
        farmStructures(banks,this,this.cover,i,j,this.envelope)
        const earth=new T.Object3D()
        embankments(this.cover,i,j,(x,z)=>pavement(this,x,z),(x,y,z,yaw,slope,r)=>{
          if(onStreet(this.kit,x,z,.69)||this.envelope.floor(x,z,4.3,2,-yaw)!==-Infinity)return
          earth.position.set(x,y-.09,z);earth.rotation.set(0,yaw,slope,'YXZ')
          earth.scale.set(4.16,.56+r*.11,.87);earth.updateMatrix()
          banks.add(paving,'rubber',earth.matrix,r<.48?0x70603a:0x695934)
          earth.position.y+=.237;earth.scale.set(4.13,.224,.706);earth.updateMatrix()
          banks.add(paving,'rubber',earth.matrix,r<.32?0x79743c:0x666f2e)
          if(r<.058){
            tree(banks,x,y+.19,z,1.3+seed()*2.25,seed,2.3+seed()*3,true)
            soilShade(banks,this,x,y,z,4.1)
          }
        })
        this.bunds.set(k,banks.finish());this.scene.add(banks.group)
        this.decks.set(k,deck)
        this.lanes.set(k,deck.traffic)
        this.streets.set(k,b.finish());this.scene.add(b.group)
      }
    }
    for(const [k,m] of this.skin)if(!keep.has(k)){this.drop(m);this.skin.delete(k)}
    for(const [k,b] of this.streets)if(!keep.has('r'+k)){
      b.dispose();this.streets.delete(k)
      this.bunds.get(k)?.dispose();this.bunds.delete(k)
      this.decks.get(k)?.dispose();this.decks.delete(k);this.lanes.delete(k)
    }
  }
  private drop(m:Surface){
    m.userData.mask.dispose()
    m.removeFromParent()
    const skin=m.userData.skin as T.MeshStandardMaterial
    m.geometry.dispose();skin.map?.dispose();skin.dispose()
  }
  dispose(){
    for(const m of this.skin.values())this.drop(m)
    for(const b of this.streets.values())b.dispose()
    for(const b of this.bunds.values())b.dispose()
    for(const b of this.decks.values())b.dispose()
    this.power?.dispose()
    this.traffic?.dispose();this.support.dispose()
  }
}
