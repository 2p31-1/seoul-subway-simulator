import {subwayEntrances} from './subway-entrances.ts'
import {streetLifts} from './stations/street-lifts.ts'
import {FarBridges} from './far-bridges.ts'
import {DistantCity} from './distant-city.ts'
import {riverBusFootprint} from './riverbus.ts'
import {SeoulIcons,seoulIcon} from './seoul-icons.ts'
import * as T from 'three'
import {prefs} from '../ui.ts'
import {loadSeoulBuildings} from './infill.ts'
import {unzip} from '../city.ts'
import {SeoulBlocks,dangsanInfill,loadSeoulTrees,seoulRoofHeight,type SeoulBlock} from './seoul-facades.ts'
import {fitBuilding,insideBuilding} from './building-clearance.ts'
import {namedRow} from './stations/town.ts'
import {noryangjinMarket,onHorizon} from './seoul-landmarks.ts'
import {streetLighting} from './street-finish.ts'
import {SeoulLand} from './seoul-land.ts'
import {Clearance} from './clearance.ts'
import {riverData} from './riverside.ts'
import {Batch,random,PI,tint} from './geometry.ts'
import {canvasMap,type LightMode, type Surfaces} from './materials.ts'
import type {Course} from '../course.ts'

type Block=SeoulBlock
const tile=176
const key=(i:number,j:number)=>i+','+j
let cached:Promise<Map<string,Block[]>>|undefined
let seoulBlocks:typeof cached
const skylineTiles=new Map<string,Block[]>()
const seoulBuildings='./data/seoul-buildings.bin'
async function parse(file='/data/buildings.bin'){
  const arr:Block[]=file===seoulBuildings?await loadSeoulBuildings(file):JSON.parse(new TextDecoder().decode(await unzip(file)))
  const all=new Map<string,Block[]>()
  for(const row of arr){
    const b=file===seoulBuildings?namedRow(dangsanInfill(row)):row
    if(file===seoulBuildings&&(riverBusFootprint(b[0],b[1])||seoulIcon(b[0],b[1])))continue
    const k=key(Math.floor(b[0]/tile),Math.floor(b[1]/tile))
    if(!all.has(k))all.set(k,[])
    all.get(k)!.push(b)
    if(file===seoulBuildings&&(onHorizon(b[0],b[1],b[5])||seoulIcon(b[0],b[1],true))){
      if(!skylineTiles.has(k))skylineTiles.set(k,[])
      skylineTiles.get(k)!.push(b)
    }
  }
  return all
}
// Pane limits in pixels within each 627 px source module. The window
// openings, balcony parapets and office spandrels are different on every
// sheet. Keep four-by-four alternatives for occupancy and curtain colour.
const panes=[
  {x:[[58,112],[118,170],[316,369],[374,438],[445,500]],y:[[90,131],[269,313],[450,497]]},
  {x:[[67,124],[130,183],[358,385],[393,425],[431,481],[488,524]],y:[[81,129],[266,311],[450,497]]},
  {x:[[46,107],[113,171],[188,242],[249,305],[324,377],[383,440],[458,512],[520,579]],y:[[42,128],[219,305],[399,485],[581,623]]},
  {x:[[7,59],[66,118],[125,177],[185,242],[249,311],[318,372],[379,431],[439,496],[505,557],[565,620]],y:[[23,116],[152,244],[278,369],[403,498],[533,621]]}
]
function windowLight(n:number){
  const rng=random(n+8191),layout=panes[n]
  const map=canvasMap(1024,1024,p=>{
    p.fillStyle='#000';p.fillRect(0,0,1024,1024)
    for(let y=0;y<4;y++)for(let x=0;x<4;x++){
      p.save();p.translate(x*256,y*256);p.scale(256/(.494*1254),256/(.494*1254));p.translate(-3.762,-3.762)
      for(const [a,b] of layout.y){
        let occupied=false,tone=''
        for(const [i,[l,r]] of layout.x.entries()){
          if(i===0||i%2===0||rng()<.31){
            occupied=rng()<(n>1?.39:.57)
            tone=n>1?(rng()<.31?'#ffda94':'#c5dfef'):(rng()<.28?'#e4eff8':'#ffd28a')
          }
          if(!occupied)continue
          const height=b-a
          const shade=rng()>.78?rng()*.57*height:0
          const glow=p.createLinearGradient(0,a,0,b)
          glow.addColorStop(0,tone);glow.addColorStop(.5,tone+'df');glow.addColorStop(1,tone+'79')
          p.globalAlpha=.47+rng()*.5
          p.fillStyle=glow;p.fillRect(l,a+shade,r-l,height-shade)
          p.fillStyle=tone+'63';p.fillRect(l,a,r-l,shade)
          if(n<2&&rng()>.32){
            for(let j=0;j<6;j++){p.fillStyle='#44271044';p.fillRect(l+j*(r-l)/6,a,3,height)}
          }
          if(n>=2&&shade<4){p.fillStyle='#fcfffc';p.fillRect(l+7,a+14,r-l-14,3)}
          if(i%3===1&&rng()>.58){p.fillStyle='#151921b3';p.fillRect(l+3,b-height*.27,(r-l)*.53,height*.27)}
        }
      }
      p.restore()
    }
  })
  map.wrapS=map.wrapT=T.RepeatWrapping
  return map
}
function facade(kit:Surfaces,n:number,mode:LightMode){
  const id='facade'+n+mode
  if(kit.has(id))return id
  const night=mode==='night',day=mode==='day'
  const tex=kit.facades
  const lit=day?undefined:kit.keep(windowLight(n))
  const mat=new T.MeshStandardMaterial({map:tex,roughness:n===3?.27:.78,metalness:n===3?.26:.03})
  if(lit){mat.emissiveMap=lit;mat.emissive.set(0xfff8ec);mat.emissiveIntensity=night?1.26:.47}
  // The four regions differ only by uniforms. Share the GL program.
  mat.customProgramCacheKey=()=> 'city-uv3'
  mat.onBeforeCompile=shader=>{
    shader.uniforms.region={value:new T.Vector2((n%2)*.5,n<2?.5:0)}
    shader.uniforms.moduleSize={value:new T.Vector2(n===3?18:11,n===3?18.5:10)}
    shader.vertexShader='uniform vec2 moduleSize;\n'+shader.vertexShader.replace('#include <uv_vertex>',`
      #include <uv_vertex>
      #ifdef USE_INSTANCING
        vec2 scale=vec2(abs(normal.x)>.4 ? length(instanceMatrix[2].xyz) : length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz));
        vMapUv=uv*max(vec2(1.),floor(scale/moduleSize+.45));
        vec2 buildingSeed=fract(instanceMatrix[3].xz*vec2(.17317,.0912));
        if(buildingSeed.y>.5)vMapUv.x=-vMapUv.x;
        #ifdef USE_EMISSIVEMAP
          vEmissiveMapUv=(vMapUv+floor(buildingSeed*4.))*.25;
        #endif
      #endif
    `)
    shader.fragmentShader='uniform vec2 region;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
      vec2 uvRect=region+.003+fract(vMapUv)*.494;
      vec4 building=textureGrad(map,uvRect,dFdx(vMapUv)*.494,dFdy(vMapUv)*.494);
      diffuseColor*=building;
    `)
  }
  return kit.set(id,mat)
}
export class Skyline{
  private all=new Map<string,Block[]>()
  private distant:[number,number,number,number,number,number,number][]=[]
  private horizon?:Batch
  private farRoads?:Batch
  private parked?:Batch
  private farKey=''
  private distantCity?:DistantCity
  private icons?:SeoulIcons
  private bridges?:FarBridges
  private origin={x:0,z:0}
  private built=new Map<string,Batch>()
  /** Goes up when tiles or streets come and go. */
  get revision(){return this.changes+(this.land?.changes??0)}
  private changes=0
  private last=''
  private scene:T.Scene
  private kit:Surfaces
  private c:Course
  land?:SeoulLand
  private fitted=new WeakMap<Block,Block>()
  private footprint(row:Block){
    if(!this.land)return row
    let fit=this.fitted.get(row)
    if(!fit){
      fit=fitBuilding(row,this.land.buildingRoads)
      this.fitted.set(row,fit)
    }
    return fit
  }
  roof(x:number,z:number){
    if(!this.land)return -Infinity
    let top=-Infinity
    const u=Math.floor(x/tile),v=Math.floor(z/tile)
    for(let i=u-1;i<=u+1;i++)for(let j=v-1;j<=v+1;j++){
      const rows=this.all.get(key(i,j))
      if(!rows)continue
      for(const row of rows){
        if(!insideBuilding(row,x,z)||!insideBuilding(this.footprint(row),x,z))continue
        top=Math.max(top,this.ground(row[0],row[1])+seoulRoofHeight(row,x,z))
      }
    }
    return top
  }
  private floor?:T.Mesh
  private envelope!:Clearance
  constructor(scene:T.Scene,kit:Surfaces,c:Course){this.scene=scene;this.kit=kit;this.c=c}
  async load(){
    // A glide can start above a fully underground Seoul line.
    if(!this.c.line.code.startsWith('K')&&!this.c.track.zones.some(z=>!z[1]))return
    this.envelope=new Clearance(this.c)
    if(this.c.line.code.startsWith('K')){
      this.land=new SeoulLand(this.scene,this.c,this.kit,this.envelope)
      const [blocks]=await Promise.all([seoulBlocks??=parse(seoulBuildings),this.land.load(),loadSeoulTrees(this.kit)])
      this.all=blocks
      const land=this.land
      land.roofAt=(x,z)=>this.roof(x,z)
      this.bridges=new FarBridges(this.scene,this.c)
      this.icons=new SeoulIcons(this.scene,(x,z)=>land.ground(x,z))
      const distant=this.distantCity=new DistantCity(this.scene,(x,z)=>land.roadBase(x,z))
      for(const rows of blocks.values())for(const row of rows){
        if(row[5]>=22&&!seoulIcon(row[0],row[1],true))distant.add(row)
      }
      for(const rows of Object.values(land.backgroundTowers))for(const [x,z,w,l,yaw,h] of rows){
        if(h<22||seoulIcon(x,z,true)||riverBusFootprint(x,z))continue
        if(blocks.get(key(Math.floor(x/tile),Math.floor(z/tile)))?.some(r=>r[0]===x&&r[1]===z))continue
        distant.add([x,z,w,l,yaw,h],true)
      }
      return
    }
    const [all,sky]=await Promise.all([cached??=parse(),unzip('/data/sky.bin')])
    this.all=all;this.distant=JSON.parse(new TextDecoder().decode(sky))
    if(this.c.line.code==='T'){
      const {buildings}=await riverData()
      const rng=random(3103)
      for(const [x,z,w,l,rotation,known] of buildings){
        const h=known||Math.min(42,Math.round(5+rng()*Math.sqrt(w*l)*.68))
        this.distant.push([x,z,w,l,rotation,h,1])
      }
    }
  }
  prepare(mode:LightMode){
    if(!this.all.size)return
    if(!this.floor&&!this.land){
      this.floor=new T.Mesh(new T.PlaneGeometry(3800,3800),new T.MeshStandardMaterial({color:0x434a47,roughness:.9}))
      this.floor.rotation.x=-PI/2;this.floor.visible=false;this.scene.add(this.floor)
    }
    const sample=this.land?new SeoulBlocks(this.c,this.kit,'Seoul materials'):new Batch(this.c,this.kit,'Facade materials')
    if(sample instanceof SeoulBlocks)sample.building([0,0,12,14,0,22],0,mode)
    else for(let n=0;n<4;n++)sample.block(facade(this.kit,n,mode),0,0,0,1,1,1)
    sample.group.visible=false
    this.scene.add(sample.finish().group)
    return sample
  }
  private distanceBlocks(cx:number,cz:number,mode:LightMode){
    const interval=this.land?tile:580
    const k=key(Math.floor(cx/interval),Math.floor(cz/interval))+mode
    if(k===this.farKey)return
    this.farKey=k
    this.origin={x:cx,z:cz}
    this.horizon?.dispose()
    this.farRoads?.dispose();this.parked?.dispose()
    const b=this.horizon=this.land?new SeoulBlocks(this.c,this.kit,'Seoul skyline'):new Batch(this.c,this.kit,'Tokyo skyline')
    if(this.land&&b instanceof SeoulBlocks){
      const land=this.land
      const roads=this.farRoads=new Batch(this.c,this.kit,'Distant road bridges')
      const parked=this.parked=new Batch(this.c,this.kit,'Parked cars')
      land.skyline(b,cx,cz,row=>{
        const [x,z,w,l]=row
        if(riverBusFootprint(x,z)||seoulIcon(x,z,Math.hypot(cx-x,cz-z)>=3200))return
        const tileRows=this.all.get(key(Math.floor(x/tile),Math.floor(z/tile)))
        if(tileRows?.some(v=>v[0]===x&&v[1]===z&&v[2]===w&&v[3]===l))return
        b.building(this.footprint(row),land.ground(x,z),mode)
      })
      // The same footprint can be close to another line but distant from
      // this camera. Keep a cheap silhouette until the detailed block loads.
      const u=Math.floor(cx/tile),v=Math.floor(cz/tile)
      // The IFC towers and Parc.1 are 2.5–3 km from the north bank.
      // Stream their real footprints out to the camera's haze boundary.
      for(let i=-20;i<=20;i++)for(let j=-20;j<=20;j++){
        const range=Math.max(Math.abs(i),Math.abs(j))
        if(range<=3)continue
        const rows=(range>12?skylineTiles:this.all).get(key(u+i,v+j))
        if(!rows)continue
        for(const row of rows){
          const [x,z,w,l,,height]=row
          // Retain low shopfronts on the first two rings outside the
          // detailed tiles, then reduce density as projected area falls.
          if(height<14&&range>5&&w*l<(range>8?530:240))continue
          if(seoulIcon(x,z,true)){
            if(Math.hypot(cx-x,cz-z)>=3200)continue
          }else if(height<32&&i*i+j*j>144)continue
          b.building(this.footprint(row),land.ground(x,z),mode)
        }
      }
      if(Math.hypot(-3337-cx,5122-cz)<3200)b.tower63(this.land.ground(-3337,5122),mode)
      if(Math.hypot(cx+3558,cz-5695)<2400)noryangjinMarket(b,land.ground(-3558,5695),mode)
      if(Math.hypot(-1820-cx,4554-cz)<1300)b.ichon(this.land,this.envelope,roads,parked)
      this.scene.add(roads.finish().group,parked.finish().group)
    }
    for(const [x,y,w,l,azimuth,h,ground] of this.distant){
      if((x-cx)**2+(y-cz)**2>2480**2)continue
      const id=facade(this.kit,h>34?3:h>17?2:h>10?1:0,mode)
      const ink=(Math.imul(x,43271)^Math.imul(y,41293))>>>0
      const colors=[0xedeef1,0xcac1b5,0xe2d6c9,0xbcb8aa,0xbac2c5]
      const extension=x>6630&&x<10940&&y>-340&&y<3630?4:24
      const bottom=Math.max(ground-extension,this.envelope.floor(x,y,w,l,azimuth*.001))
      const high=ground+h
      if(high>bottom+.18)b.block(id,x,(high+bottom)*.5,y,w,high-bottom,l,tint(colors[ink%colors.length],.68+(ink%300)*.001),-azimuth*.001)
    }
    this.scene.add(b.finish().group)
    this.horizon.group.traverse(o=>{o.castShadow=false;o.receiveShadow=false})
  }
  update(d:number,mode:LightMode,time=0,eye?:{x:number,y:number,z:number},extent?:readonly [number,number]){
    if(!this.all.size)return
    const p=eye??this.c.frame(d)
    const i=Math.floor(p.x/tile),j=Math.floor(p.z/tile)
    const active=!!eye||!this.c.tunnel(d)||!this.c.tunnel(d+335)||!this.c.tunnel(d-335)
    const aboveWater=this.c.track.water?.some(([a,b])=>a-225<d&&d<b+220)
    this.land?.update(p.x,p.z,active,time,mode,extent,d)
    if(this.land){
      streetLighting(this.kit,mode,prefs.weather)
      if(this.kit.has('Seoul bark'))this.kit.material('Seoul bark').visible=prefs.terrain
    }
    if(active)this.distanceBlocks(p.x,p.z,mode)
    const {x,z}=this.origin
    this.icons?.update(x,z,mode,active)
    this.bridges?.update(p.x,p.z,mode,active&&prefs.roads,d)
    this.distantCity?.update(x,z,mode,active&&prefs.weather==='clear',prefs.quality==='low',(u,v,h,bg)=>{
      if(bg)return Math.max(Math.abs(Math.floor(u/250)-Math.floor(x/250)),Math.abs(Math.floor(v/250)-Math.floor(z/250)))<=9
      const dx=Math.floor(u/tile)-i,dz=Math.floor(v/tile)-j
      const r=Math.max(Math.abs(dx),Math.abs(dz))
      return r<=12&&(h>=32||dx*dx+dz*dz<=144)||r<=20&&onHorizon(u,v,h)
    })
    if(this.horizon)this.horizon.group.visible=active
    if(this.farRoads)this.farRoads.group.visible=active&&prefs.roads
    if(this.parked)this.parked.group.visible=active&&prefs.cars
    if(this.floor){
      this.floor.position.set(p.x,aboveWater?Math.min(-5,p.y-10):p.y-8.4,p.z)
    }
    const k=key(i,j)+mode+active
    if(k===this.last)return
    if(!this.last.includes(mode)){
      for(const b of this.built.values())b.dispose()
      this.built.clear()
    }
    this.last=k
    const need=new Set<string>()
    if(active){
      for(let a=i-3;a<=i+3;a++)for(let z=j-3;z<=j+3;z++){
        const id=key(a,z)
        need.add(id)
        if(this.built.has(id))continue
        const buildings=this.all.get(id)
        const b=this.land?new SeoulBlocks(this.c,this.kit,'Seoul '+id):new Batch(this.c,this.kit,'City '+id)
        const rng=random(a*27217+z*19183)
        if(buildings)for(const row of buildings){
          const [x,y,w,l,yaw,height]=row
          const datum=this.ground(x,y)
          const low=this.envelope.floor(x,y,w+.2,l+.23,yaw*.001)
          if(this.land&&b instanceof SeoulBlocks){
            if(low<=datum&&!this.land.onTrack(x,y,w,l,yaw*.001)){
              b.building(this.footprint(row),datum,mode,this.land,low)
              b.courtyard(row,this.land,this.envelope)
            }
            continue
          }
          const area=w*l
          const h=height||Math.min(72,Math.round((area>160?2+rng()*Math.sqrt(area)/4:1+rng()*2)*3.1))
          const type=h<=8?0:h<16?1:h<34?2:3
          const depth=Math.min(54,datum-low)
          const paint=tint([0xd2d6d3,0xffeddf,0xcec8b9,0xe9ded4][rng()*4|0],.57+rng()*.47)
          const bottom=Math.max(datum,low),top=h+datum
          if(top<bottom+.2)continue
          if(depth>0)b.block('base',x,datum+.015-depth*.5,y,w-.03,depth+.03,l-.03,0x696665,-yaw*.001)
          b.block(facade(this.kit,type,mode),x,(top+bottom)*.5,y,w,top-bottom,l,paint,-yaw*.001)
          b.block('base',x,h+datum,y,w+.2,.27,l+.23,0x808381,-yaw*.001)
          if(w>4&&l>5)b.block('base',x,h+datum+.8,y,Math.min(4,w*.33),1.6,Math.min(4,l*.52),0x9b9e9e,-yaw*.001)
        }
        if(this.land)subwayEntrances(b,this.land,id)
        if(this.land)streetLifts(b,this.land,id)
        if(a===-39&&z===20&&this.land&&b instanceof SeoulBlocks)b.dangsanStreet(this.land)
        this.built.set(id,b.finish());this.scene.add(b.group)
      }
    }
    if(this.floor)this.floor.visible=active
    for(const [key,b] of this.built)if(!need.has(key)){b.dispose();this.built.delete(key)}
    this.changes++
  }
  /** What bears a person near a point. Buildings reach out of their tile. */
  *solid(x:number,z:number){
    for(let i=Math.floor((x-70)/tile);i<=Math.floor((x+70)/tile);i++)
      for(let j=Math.floor((z-70)/tile);j<=Math.floor((z+70)/tile);j++){
        const b=this.built.get(key(i,j))
        if(b)yield b.group
      }
    if(this.land)yield* this.land.solid(x,z,60)
  }
  ground(x:number,y:number){
    if(this.land)return this.land.ground(x,y)
    if(this.c.line.code.startsWith('K'))return Infinity
    let best=Infinity,h=0
    for(const p of this.c.track.path){
      const r=(p[0]-x)**2+(p[1]-y)**2
      if(r<best){best=r;h=this.c.surfaceLevel(p[2])}
    }
    return h-.4
  }
  dispose(){
    this.land?.dispose()
    this.bridges?.dispose()
    this.icons?.dispose();this.distantCity?.dispose()
    this.horizon?.dispose()
    this.farRoads?.dispose();this.parked?.dispose()
    for(const b of this.built.values())b.dispose()
    if(this.floor){this.floor.removeFromParent();this.floor.geometry.dispose();(this.floor.material as T.Material).dispose()}
  }
}
