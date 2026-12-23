import {gyeyangPlot} from './stations/gyeyang-front.ts'
import {arexMappedSiding} from './stations/arex-halls.ts'
import {geumjeongMapped,geumjeongLevel} from './geumjeong.ts'
import {oksuPark} from './oksu-park.ts'
import {irisGarden} from './stations/iris-garden.ts'
import {oksuMapped} from './oksu-station.ts'
import {ttukseomPaved,ttukseomRoads} from './ttukseom.ts'
import {oksuGround,oksuPath,oksuRailLevel} from './oksu-bank.ts'
import {FarCorridor,corridorReach,distantProfile} from './far-corridor.ts'
import {FarLand} from './far-land.ts'
import {farBridgeDeck} from './han-crossings.ts'
import * as T from 'three'
import {campusLinks,campusRoads} from './campus.ts'
import {namwiryeWall} from './namwirye.ts'
import {campusOffset,hanyangRoads,hillGrid,hillLevel,onHanyangHill,refineHanyang} from './hanyang-seoul.ts'
import {neighbourMapped} from './stations/neighbour.ts'
import {besideIsland,onIsland} from './daebang-platforms.ts'
import {mappedRow} from './mapped-roads.ts'
import {onSuwonIsland,wideRow} from './wide-yards.ts'
import {SidetrackLevels,drawSidetrackBed,onPlatform,sidetrackMastClear} from './sidetrack-support.ts'
import {hanyangOverlay} from './hanyang-yard.ts'
import {yeojuMapped} from './stations/yeoju-yard.ts'
import {woodland,type Woodland} from './woodland.ts'
import {unyeonWoods} from './unyeon-woods.ts'
import {coverAt,decodeCover,type Cover} from '../seoul/cover.ts'
import {fields,landMask,embankments} from './fields.ts'
import {farmStructures,jeongokLots,soilShade} from './farmland.ts'
import {pavement,ridgeRoof,skylineFog} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'
import {vergeLand} from './verge.ts'
import {PowerLines} from './powerlines.ts'
import {prefs} from '../ui.ts'
import {RoadTraffic,type TrafficLane} from './road-traffic.ts'
import {roadGrade,RoadTile} from './seoul-roads.ts'
import {corrected} from './road-grade.ts'
import {koreanStalls} from './korean-stalls.ts'
import {loadShopMap} from './shop-map.ts'
import {loadRoadFeatures} from './road-features.ts'
import {banghwaDeck} from './magok.ts'
import {metroBridgeRoads} from './seoul-bridges.ts'
import {spans} from './bridges.ts'
import {waterLevel,riverCover,riverBed,loadHanWater,shoreCover,tidalGrove} from './riverside.ts'
import {daebangCut,daebangRail,underpassRoof} from './daebang.ts'
import {underPortals,yardPortals} from './byeongjeom-yard.ts'
import {yardJoins} from './yard-joins.ts'
import {arexWestAt} from './arex-west.ts'
import {cutRoads} from './cut-roads.ts'
import {gapAt,isTube,outerAxis,proportions,sidingAt} from './way.ts'
import {roadAxes} from './wayside.ts'
import {yeongdeungpoMapped} from './yeongdeungpo.ts'
import {oryuMappedYard} from './oryu-yard.ts'
import {guroRightOfWay} from './guro-junction.ts'
import {anyangX} from './guil.ts'
import {yongsanTracks,type YongsanPoint} from './yongsan-tracks.ts'
import {yongsanNorthMapped} from './yongsan-north-yard.ts'
import {gyeongwonRoads,oksuApproachRoads,seobinggoRoadCut} from './gyeongwon-road.ts'
import {houseSite} from './stations/houses.ts'
import {frontSite} from './stations/station-front.ts'
import {gyeongwonBuilding,gyeongwonCutting,gyeongwonMapped} from './gyeongwon-yard.ts'
import {unzip} from '../city.ts'
import {mix,smoothstep} from '../lines.ts'
import type {Course} from '../course.ts'
import {tree,type SeoulBlock} from './seoul-facades.ts'
import {Batch,random} from './geometry.ts'
import type {LightMode,Surfaces} from './materials.ts'
import {railDecks} from './rail-ground.ts'
import {walledCut} from './stations/sindun.ts'
import {stoneCut} from './stations/pungsan.ts'
import {bankReach} from './sindap-bank.ts'
import type {Clearance} from './clearance.ts'

type Raster=Record<string,number[]>
type Sections=Record<string,number[][]>
type Crown=[x:number,y:number,z:number,height:number,width:number,seed:number]
type Surface=T.Mesh<T.PlaneGeometry,T.MeshStandardMaterial>
const size=4096
const key=(x:number,z:number)=>x+','+z
// Trees, banks and columns ask about points a few metres apart, so keep the
// few rows of a tile which reach each 16 m square. Rows never change once a
// line is open.
const close=6,nearby=new WeakMap<number[][],Map<number,number[][]>>(),none:number[][]=[]
function near(rows:number[][],x:number,z:number){
  let squares=nearby.get(rows)
  if(!squares)nearby.set(rows,squares=new Map())
  const i=Math.floor(x/16),j=Math.floor(z/16),id=i*65536+j
  let list=squares.get(id)
  if(!list){
    list=rows.filter(([a,b,u,v,w=4])=>{
      const r=w*.5+close+.01
      return Math.min(a,u)-r<i*16+16&&Math.max(a,u)+r>i*16&&Math.min(b,v)-r<j*16+16&&Math.max(b,v)+r>j*16
    })
    squares.set(id,list=list.length?list:none)
  }
  return list
}
// Jamsil, Dongho and Dongjak already include the two roadways
// in seoulBridge. Generic OSM road heights would draw another deck below.
// Keep crossing streets, ramps and the original shared map for other lines.
export const bridgeRoads=(c:Course,roads:Sections)=>lineRoads(c,cutRoads(c,roads))
function lineRoads(c:Course,roads:Sections):Sections{
  if(c.line.code==='K7')return ttukseomRoads(roads)
  if(c.line.code==='Kc')return gyeongwonRoads(roads)
  if(c.closedCircuit)return metroBridgeRoads(c,hanyangRoads(roads))
  if(/^K[234]$/.test(c.line.code))return metroBridgeRoads(c,c.line.code==='K3'?oksuApproachRoads(roads):roads)
  if(c.line.code!=='Ke')return roads
  const result:Sections=Object.create(roads)
  for(const {a,b,mid} of spans(c)){
    const p=c.frame(mid)
    if(p.x>-25000)continue // rail-only Magok
    const radius=(b-a)/2+60
    for(let i=Math.floor((p.x-radius)/250);i<=Math.floor((p.x+radius)/250);i++)
      for(let j=Math.floor((p.z-radius)/250);j<=Math.floor((p.z+radius)/250);j++){
        const k=key(i,j),rows=roads[k]
        if(!rows)continue
        const keep=rows.filter(([x,z,u,v,w,bridge,,,freeway])=>{
          if(!(bridge||freeway)||w<5)return true
          const cx=(x+u)/2,cz=(z+v)/2
          let d=mid+(cx-p.x)*p.dx+(cz-p.z)*p.dz
          if(d>a-120&&d<b+120){
            const q=c.frame(d)
            d+=(cx-q.x)*q.dx+(cz-q.z)*q.dz
          }
          if(d<a||d>b)return true
          const q=c.frame(d)
          return Math.hypot(cx-q.x,cz-q.z)>50||
            Math.abs((u-x)*q.dx+(v-z)*q.dz)<.95*Math.hypot(u-x,v-z)
        })
        if(keep.length!==rows.length)result[k]=keep
      }
  }
  return result
}
const read=async<T>(name:string):Promise<T>=>JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-'+name+'.bin')))
let loaded:Promise<[Raster,[Sections,Sections],Cover,Sections,void,void,Woodland,void]>|undefined
const paving=new T.BoxGeometry()

// Grid heights are projected into the same local metres as the track. Lower
// only the surface around the railway, leaving the rail profile untouched.
type GroundShader=Parameters<T.MeshStandardMaterial['onBeforeCompile']>[0]
function excludeTunnel(shader:GroundShader){
  shader.vertexShader='attribute vec3 tunnelFrame; varying vec3 tunnelCut;\n'+shader.vertexShader.replace(
    '#include <begin_vertex>','#include <begin_vertex>\ntunnelCut=vec3(tunnelFrame.x,position.y-tunnelFrame.y,tunnelFrame.z);')
  shader.fragmentShader='varying vec3 tunnelCut;\n'+shader.fragmentShader.replace(
    '#include <clipping_planes_fragment>',`#include <clipping_planes_fragment>
    if(tunnelCut.z>0.0 && abs(tunnelCut.x)<6.4 && tunnelCut.y>-.64 && (tunnelCut.y<7.32 || tunnelCut.z>100.0))discard;`)
}

// `tunnelFrame.z` above which the ground is left out at any height, not only
// as high as a tunnel: between the retaining walls of an open cut.
const sky=100
/** Height over the rails of the walls beside an open cut. */
export const cutRise=(c:Course,d:number)=>namwiryeWall(c,d)??c.surfaceLevel(d)-c.frame(d).y

export class SeoulLand{
  private tunnelNodes=new Map<number,{range:number,x:number,y:number,inside:number}>()
  private far?:FarLand
  private corridor?:FarCorridor
  private spans?:Batch
  private power?:PowerLines
  roofAt?:(x:number,z:number)=>number
  private raster:Raster={}
  private yards:Sections={}
  private cover:Cover={}
  private woodland:Woodland={}
  private roads:Sections={}
  private hamlet?:SeoulBlock[]
  private towers:Sections={}
  private grain?:T.Texture
  private crowns=new Map<string,Crown[]>()
  private skin=new Map<string,Surface>()
  private bunds=new Map<string,Batch>()
  private streets=new Map<string,Batch>()
  private decks=new Map<string,RoadTile>()
  private lanes=new Map<string,TrafficLane[]>()
  traffic?:RoadTraffic
  private support=new T.MeshStandardMaterial({color:0x68665b,roughness:1})
  private visibility=-1
  private cut=new Map<string,number>()
  private roadSurface?:ReturnType<typeof roadGrade>
  private terrainNodes=new Map<number,number>()
  private junction=new Map<string,YongsanPoint[]>()
  private last=''
  changes=0
  private scene:T.Scene
  private c:Course
  private kit:Surfaces
  private envelope:Clearance
  constructor(scene:T.Scene,course:Course,kit:Surfaces,envelope:Clearance){
    this.support.onBeforeCompile=excludeTunnel
    this.scene=scene;this.c=course;this.kit=kit;this.envelope=envelope
  }
  async load(){
    const [raster,[roads,towers],cover,yards,,,trees]=await (loaded??=Promise.all([read<Raster>('dem'),read<[Sections,Sections]>('streets'),unzip('./data/seoul-cover.bin').then(decodeCover),read<Sections>('yards'),loadRoadFeatures(),loadShopMap(),read<Woodland>('woodland'),loadHanWater()]))
    this.traffic=new RoadTraffic(this.scene,this.kit)
    this.yards=yards
    this.cover=riverCover(this.c,cover)
    this.woodland=trees
    vergeLand.set(this.c,this)
    const c=this.c
    this.raster=raster;this.roads=bridgeRoads(c,await campusRoads(roads));this.towers=towers
    this.power=new PowerLines(this.scene,this.c,this.kit,this,this.envelope)
    await this.power.load()
    this.shapeTerrain()
    this.roadSurface=roadGrade(this.c,this,this.envelope,this.roads)
    this.corridor=new FarCorridor(this.scene,this.c,this,this.roads,this.roadSurface)
    this.terrainNodes.clear()
    this.far=new FarLand(this.scene,this.c,this,this.raster,this.cover,this.skin)
    await this.far.load()
  }
  private shapeTerrain(){
    const c=this.c
    // The 64 m elevation raster records the water surface (or the
    // bridge deck) at different heights along the same reach. Submerge
    // only water-classified cells inside a rendered river rectangle.
    // WorldCover classifies the wide road deck over Cheongdam as built-up
    // land. Look beyond both edges of the deck to recover the channel, but
    // keep the Ttukseom park under the northern approach above the water.
    const cheongdam=c.line.code==='K7'
    for(const [a,z] of c.track.water??[]){
      const p=c.frame((a+z)/2)
      const bottom=waterLevel(c,a,z)-1.15
      const length=(z-a)/2+500,range=Math.ceil(Math.hypot(1770,length)/64)
      const i=Math.round(p.x/64),j=Math.round(p.z/64)
      for(let u=i-range;u<=i+range;u++)for(let v=j-range;v<=j+range;v++){
        const x=u*64,y=v*64,dx=x-p.x,dz=y-p.z
        if(Math.abs(dx*p.dx+dz*p.dz)>length||Math.abs(dx*p.dz-dz*p.dx)>1760)continue
        if(!this.water(x,y)){
          const across=(r:number)=>this.water(x-r*p.dz,y+r*p.dx)&&this.water(x+r*p.dz,y-r*p.dx)
          if(!across(32)&&!(cheongdam&&across(64)))continue
        }
        this.cut.set(key(u,v),Math.min(this.raw(u,v),bottom))
      }
    }
    const yardRange=new Map<string,number>()
    const yongsan=c.stations.find(s=>s.stop.name==='용산')?.d
    const hannam=c.line.code==='Kc'?c.stations.find(s=>s.stop.code==='K113')?.d:undefined
    const wangsimni=c.line.code==='Kc'?c.stations.find(s=>s.stop.code==='K116')?.d:undefined
    gyeongwonCutting(c,this.tunnelNodes)
    if(hannam!==undefined)seobinggoRoadCut(this.tunnelNodes)
    const portals=c.track.zones.filter((zone,i,zones)=>i>0&&zone[1]!==zones[i-1][1]).map(([d])=>d)
    const river=(d:number)=>!cheongdam&&!/^K[cef]/.test(c.line.code)&&!!c.track.water?.some(([a,b])=>{
      // The banks stay up behind high walls, which begin 10 m from the water (way.ts).
      const bank=c.line.code.startsWith('K')&&cutRise(c,d)>3?10:42
      return a-bank<d&&d<b+bank
    })
    const plain=(d:number)=>{
      const first=c.before(d)
      return c.line.code.startsWith('K1')&&(first.stop.name==='연천'||c.stations[first.index+1].stop.name==='연천')
    }
    // From the Baekbin approach to Hannam the transverse roads and the
    // station yards sit on the ground. Keep the adjacent DEM triangles
    // close to the ballast, preserving river banks beyond the railway.
    const gyeongwon=(d:number)=>hannam!==undefined&&yongsan!==undefined&&(d-yongsan)*c.dir>=460&&(d-hannam)*c.dir<150
      ||wangsimni!==undefined&&(d-wangsimni)*c.dir>=-155&&(d-wangsimni)*c.dir<234
    const yard=(d:number)=>yongsan!==undefined&&c.line.code.startsWith('K1')&&(d-yongsan)*c.dir>-740&&(d-yongsan)*c.dir<510
    // The outer tracks and platforms of a station reach past the 6.4 m that the
    // shader leaves out, so the ground stays below them.
    const station=(d:number)=>c.stations.some(s=>Math.abs(s.d-d)<s.half+12)
    // Retaining walls hold the ground up beside the line, see way.ts.
    const walled=(d:number)=>c.line.code.startsWith('K')&&d>0&&d<c.length&&cutRise(c,d)>.8&&
      !river(d)&&!plain(d)&&!gyeongwon(d)&&!yard(d)&&!arexWestAt(c,d)&&!walledCut(c,d)&&!station(d)&&!(c.line.code.startsWith('K1')&&c.nearest(d).stop.code==='139')
    // Ground nearest to walls over 3 m high follows that stretch alone. The lower
    // cut before and behind it, down to a river say, would strip the walls.
    const nearest=new Map<string,{r:number,d:number}>()
    for(let d=-128;d<c.length+128;d+=24){
      if(c.closedCircuit&&(d<0||d>c.length)||c.tunnel(d)&&!walled(d))continue
      const p=c.frame(d),i=Math.round(p.x/64),j=Math.round(p.z/64)
      for(let u=i-2;u<=i+2;u++)for(let v=j-2;v<=j+2;v++){
        const k=key(u,v),r=Math.hypot(p.x-u*64,p.z-v*64)
        if(r<=130&&r<(nearest.get(k)?.r??Infinity))nearest.set(k,{r,d})
      }
    }
    for(let d=-128;d<c.length+128;d+=24){
      // A DEM triangle crossing the track behind a tunnel mouth can
      // hide the rails. Continue the terrain cut through the visible
      // portal throat, until the tunnel itself occludes the surface.
      if(c.closedCircuit&&(d<0||d>c.length))continue
      const tunnel=c.tunnel(d)
      // Testing just two points misses short stretches of daylight
      // between adjoining cuts, for example south of Gimyujeong.
      if(tunnel&&!portals.some(p=>Math.abs(p-d)<480)){
        // Further in, the bed of a river or a valley can still be lower
        // than the roof. The raster only knows the bank beside a channel.
        const p=c.frame(d)
        if(this.raw(Math.round(p.x/64),Math.round(p.z/64))<p.y+30)this.tunnelClearance(d,portals,walled)
        continue
      }
      // Cutting the ground over a tunnel to rail elevation leaves its
      // roof exposed from above. Mask the inside instead, and cut only
      // right behind the mouth.
      if(tunnel){
        this.tunnelClearance(d,portals,walled)
        if(walled(d)||!portals.some(p=>Math.abs(p-d)<24))continue
      }
      const p=c.frame(d)
      // Upstream of the city the viaduct approaches cross fields and roads.
      // Only the classified channel above should be cut to the waterline.
      const range=2
      const i=Math.round(p.x/64),j=Math.round(p.z/64)
      // Take no more off a hillside than the formation needs in front of a
      // tunnel, or the bore stands above the ground behind its mouth.
      const mouth=Math.min(...portals.map(p=>Math.abs(p-d)))
      const low=Math.min(p.y-2,c.surfaceLevel(d)-.6)
      // Between walls the ground stays up to their coping, and only the space
      // inside is left out.
      if(!tunnel&&[-48,-24,0,24,48].some(e=>walled(d+e)))this.cutClearance(d,portals,walled)
      // The Gyeonggang line runs over low hills between its stations. The
      // straight ground estimate would dig the fields out from beside it.
      const hills=c.line.code==='Kh'?smoothstep(150,300,Math.abs(d-c.nearest(d).d)):0
      const bed=p.y-(hills&&railDecks(c).some(q=>d>q.a&&d<q.z)?4.5:2.1)
      const target=river(d)?5:plain(d)?p.y-2.1:walled(d)?p.y+cutRise(c,d)-.1:mix(mix(p.y-2,low,smoothstep(120,360,mouth)),bed,hills)
      const [near,far]=stoneCut(c,d)??walledCut(c,d)??[tunnel?95:66,130]
      for(let u=i-range;u<=i+range;u++)for(let v=j-range;v<=j+range;v++){
        const r=Math.hypot(p.x-u*64,p.z-v*64)
        if(r>130)continue
        const k=key(u,v)
        const raw=this.raw(u,v)
        if(gyeongwon(d)&&r<112){
          if(r<(yardRange.get(k)??Infinity)){
            const level=p.y-.78
            this.cut.set(k,mix(level,Math.min(level,raw),smoothstep(55,112,r)))
            yardRange.set(k,r)
          }
        }else if(yard(d)){
          // Adjacent track samples share terrain vertices. The closest
          // sample controls the flat yard, including at oblique crossings.
          if(r<(yardRange.get(k)??Infinity)){
            this.cut.set(k,mix(p.y-.85,Math.min(p.y-.85,raw),smoothstep(65,130,r)))
            yardRange.set(k,r)
          }
        }else if(!yardRange.has(k)){
          const own=nearest.get(k)?.d??d
          if(Math.abs(own-d)>=(walled(d)?48:1)&&!c.tunnel(own)&&walled(own)&&cutRise(c,own)>3)continue
          this.cut.set(k,Math.min(raw,mix(target,raw,smoothstep(near,far,r)),this.cut.get(k)??Infinity))
        }
      }
    }
    this.coverTunnels(portals)
    // The station building in the DEM spans the entire rail fan. Level
    // the underlying ground across both sides, including the shuttle stub.
    const yd=c.line.code.startsWith('K1')&&c.stations.find(s=>s.stop.code==='139')
    if(yd){
      const base=c.frame(yd.d).y-.7
      for(let i=-106;i<=-89;i++)for(let j=81;j<=94;j++){
        const u=i*64+6249.294,v=j*64-5577.896
        const t=-.89299*u+.45008*v,q=-.45008*u-.89299*v
        const r=Math.abs(q+31+Math.max(0,-t-216)*.33)
        const edge=Math.max(smoothstep(410,503,Math.abs(t)),smoothstep(130,190,r))
        if(edge<1)this.cut.set(key(i,j),mix(base,this.level(i,j),edge))
      }
    }
    // The local DEM includes the bridge deck and surrounding ramps.
    // Lower the bed under the narrow Anyangcheon channel at Guil only.
    if(c.line.code==='K1'){
      for(let i=-151;i<=-148;i++)for(let j=116;j<=127;j++){
        const z=j*64,x=i*64-anyangX(z)
        const edge=Math.max(smoothstep(57,114,Math.abs(x)),smoothstep(212,316,Math.abs(z-7750)))
        if(edge<1)this.cut.set(key(i,j),Math.min(this.level(i,j),7.5+edge*8))
      }
    }
    if(c.track.han)for(let i=-82;i<=-56;i++)for(let j=84;j<=94;j++){
      const ground=this.level(i,j),low=daebangCut(c,i*64,j*64,ground)
      if(low<ground)this.cut.set(key(i,j),low)
    }
    const ys=yongsanTracks(c)
    if(ys){
      // Keep the ground below the Gyeongui overpass at the Line 1 crossing.
      for(let i=-14;i<=-10;i++)for(let j=53;j<=59;j++)
        this.cut.set(key(i,j),Math.min(22.35,this.level(i,j)))
      for(const line of [ys.ktx,ys.spur,ys.down,ys.up,ys.oneDown,ys.oneUp]){
        for(const p of line.points){
          const k=key(Math.floor(p.x/8),Math.floor(p.z/8))
          if(!this.junction.has(k))this.junction.set(k,[])
          this.junction.get(k)!.push(p)
        }
      }
    }
  }
  // Estimated depths leave some bores above the ground where a valley is too
  // short for the ruling grade. Bank earth over them, clear of the mouths.
  private coverTunnels(portals:number[]){
    const c=this.c,nodes=new Map<string,{range:number,level:number}>()
    const {roof,tubeR,cy}=proportions(c)
    for(let d=0;d<c.length;d+=16){
      const p=c.frame(d),s=c.layoutSign(d),mid=c.tunnel(d)?1.93*s:0
      const x=p.x-p.dz*mid,z=p.z+p.dx*mid
      const covered=c.tunnel(d)&&!portals.some(q=>Math.abs(q-d)<36)
      const level=covered?p.y+(isTube(c,d)?tubeR+cy+.3:roof+.4)+1.8:-Infinity
      const i=Math.round(x/64),j=Math.round(z/64)
      for(let u=i-3;u<=i+3;u++)for(let v=j-3;v<=j+3;v++){
        const k=key(u,v),range=Math.hypot(u*64-x,v*64-z)
        if(range<160&&range<(nodes.get(k)?.range??Infinity))nodes.set(k,{range,level})
      }
    }
    for(const [k,{range,level}] of nodes){
      const [i,j]=k.split(',').map(Number),low=this.level(i,j)
      if(level<=low||this.water(i*64,j*64))continue
      this.cut.set(k,mix(level,low,smoothstep(92,160,range)))
    }
  }
  // Keep the hill intact beyond the mouth. Only mask fragments that
  // intrude into the tunnel, for both textured and plain ground materials.
  // Signed offsets interpolate over the same triangles as the surface.
  private tunnelClearance(d:number,portals:number[],walled:(d:number)=>boolean){
    const p=this.c.frame(d)
    const i=Math.round(p.x/32),j=Math.round(p.z/32)
    // The mask is 12.8 m wide and ends 7.32 m above the rails. Fit it to the
    // bore, or daylight shows through the ground around a narrow one and
    // the ground lies on the outer tracks of a wide one.
    const {side,tubeR,cy}=proportions(this.c),tube=isTube(this.c,d),centre=tube?0:gapAt(this.c,d)/2
    // At Chowol the ground falls below the platforms before the exit.
    const st=this.c.nearest(d),platforms=this.c.line.code==='Kh'&&Math.abs(d-st.d)<=st.half+3?st.edge+(st.width||5.3)+.4:0
    const scale=6.4/(tube?tubeR*.8:centre+Math.max(platforms,side+.2-Math.min(0,sidingAt(this.c,d)))),drop=tube?7.22-tubeR-cy:0
    for(let u=i-2;u<=i+2;u++)for(let v=j-2;v<=j+2;v++){
      const dx=u*32-p.x,dz=v*32-p.z,range=dx*dx+dz*dz
      const id=u*65536+v
      if(range>64*64||range>=(this.tunnelNodes.get(id)?.range??Infinity))continue
      const s=d+dx*p.dx+dz*p.dz,inside=this.inside(s,portals,walled)
      // The space between the walls keeps its width up to the headwall. Behind
      // a deep mouth nothing shows of a hole wider than the bore.
      const cut=inside>sky||inside>1&&cutRise(this.c,s)>8?this.opening(d):undefined
      const x=((dz*p.dx-dx*p.dz)*this.c.layoutSign(d)-(cut?.centre??centre))*(cut?.scale??scale)
      // Fall through zero at the headwall, wherever it is between the vertices.
      this.tunnelNodes.set(id,{range,x,y:this.c.frame(s).y-(cut?0:drop),inside})
    }
  }
  // Between retaining walls the space in front of a headwall is open as well,
  // so there it is `sky` that the value falls through.
  private inside(s:number,portals:number[],walled:(d:number)=>boolean){
    const near=portals.reduce((p,q)=>Math.abs(q-s)<Math.abs(p-s)?q:p,Infinity),mouth=Math.min(1,Math.abs(near-s)/32)
    if(!this.c.tunnel(s))return walled(s)?sky+mouth:-mouth
    return mouth<1&&walled(near+(near<s?-4:4))?sky-mouth:mouth
  }
  private opening(d:number){
    const c=this.c,left=outerAxis(c,d,-1)-bankReach(c,d,-1),right=outerAxis(c,d,1)+bankReach(c,d,1),wall=namwiryeWall(c,d)===undefined?2.83:3.72
    return {centre:(left+right)/2,scale:6.4/((right-left)/2+wall)}
  }
  // The same mask between the walls of an open cut.
  private cutClearance(d:number,portals:number[],walled:(d:number)=>boolean){
    const c=this.c,p=c.frame(d),i=Math.round(p.x/32),j=Math.round(p.z/32)
    const {centre,scale}=this.opening(d)
    // Vertices past 64 m are closed. They still carry the offset and the rail level,
    // or the opening would widen towards them where the walls end.
    for(let u=i-4;u<=i+4;u++)for(let v=j-4;v<=j+4;v++){
      const dx=u*32-p.x,dz=v*32-p.z,range=dx*dx+dz*dz
      const id=u*65536+v
      if(range>112*112||range>=(this.tunnelNodes.get(id)?.range??Infinity))continue
      const s=d+dx*p.dx+dz*p.dz
      this.tunnelNodes.set(id,{range,x:((dz*p.dx-dx*p.dz)*c.layoutSign(d)-centre)*scale,y:c.frame(s).y,
        inside:range>64*64?-10:c.tunnel(s)?this.inside(s,portals,walled):sky+Math.max(.01,Math.min(1,...portals.map(p=>Math.abs(p-s)/32)))})
    }
  }
  private onJunction(x:number,y:number,z:number){
    if(!this.junction.size)return false
    for(let i=Math.floor((x-2)/8);i<=Math.floor((x+2)/8);i++)
      for(let j=Math.floor((z-2)/8);j<=Math.floor((z+2)/8);j++){
        for(const p of this.junction.get(key(i,j))??[]){
          if(Math.abs(y-p.y)>=4.5)continue
          const dx=x-p.x,dz=z-p.z
          if(Math.abs(dx*p.dx+dz*p.dz)<=1.01&&Math.abs(dx*p.dz-dz*p.dx)<1.7)return true
        }
      }
    return false
  }
  // Keep simplified building rectangles out of the surface track footprint.
  onTrack(x:number,z:number,w:number,l:number,angle:number){
    if(this.c.line.code==='Kc'&&gyeongwonBuilding(x,z)||houseSite(this.c.line.code,x,z)||frontSite(this.c.line.code,x,z))return true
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
  private sideLevels=new SidetrackLevels()
  private formation(x:number,z:number){
    const rail=daebangRail(this.c,x,z)
    return rail!==undefined?rail-.58:this.sideLevels.at(this,this.yards,this.envelope,this.c,x,z)
  }
  // These tracks are scenery only. Player and traffic geometry use the route file.
  private sideTrackProfile(row:number[]){
    const lead=this.c.line.code==='K4'||this.c.line.code==='Kd'
      ?hanyangOverlay(this.c,row,(x,z)=>this.formation(x,z)):undefined
    if(lead===null)return
    if(lead)row=lead.row
    let wide=false
    if(this.c.line.code.startsWith('K1')){
      const moved=wideRow(this.c,besideIsland(this.c,row))
      if(!moved)return
      row=moved.row;wide=moved.own
    }
    const [x,z,u,v]=row,dx=u-x,dz=v-z
    const cx=(x+u)/2,cz=(z+v)/2,length=Math.hypot(dx,dz)
    if(yongsanNorthMapped(this.c,cx,cz))return
    if(gyeongwonMapped(this.c,cx,cz))return
    if(oksuMapped(this.c,cx,cz)||neighbourMapped(this.c,cx,cz))return
    if(mappedRow(this.c,cx,cz)||this.c.line.code.startsWith('K1')&&yeongdeungpoMapped(cx,cz)||oryuMappedYard(this.c,cx,cz))return
    if(yeojuMapped(this.c,cx,cz)||guroRightOfWay(this.c,cx,cz)||geumjeongMapped(this.c,cx,cz)||arexMappedSiding(this.c,cx,cz))return
    if(this.c.line.code==='K1'){
      const t=-.866*(cx+9573)+.5*(cz-7760),q=-.5*(cx+9573)-.866*(cz-7760)
      if(t>=-300&&t<390&&q>-6&&q<31)return
    }
    if(this.c.line.code==='K9'){
      // Local coordinates along the depot throat. Gaehwa supplies the graded yard.
      const dx=cx+16016,dz=cz+1380.1
      const along=-.940686*dx+.339278*dz,across=-.339278*dx-.940686*dz
      if(along>-155&&along<560&&across>-24&&across<133)return
    }
    // The other tracks pass over or under the player's at Daebang.
    const rail=daebangRail(this.c,cx,cz),own=rail===undefined?undefined:this.envelope.adjacent(cx,cz)
    const apart=own!==undefined&&Math.abs(own.height-rail!)>5.5
    if(length<.4||!lead&&!apart&&!wide&&this.envelope.floor(cx,cz,5,length,-Math.atan2(dx,dz))!==-Infinity)return
    const y=lead?.y??geumjeongLevel(this.c,x,z,oksuRailLevel(this.c,x,z,this.formation(x,z)))
    const h=lead?.h??geumjeongLevel(this.c,u,v,oksuRailLevel(this.c,u,v,this.formation(u,v)))
    if(this.onJunction(cx,(y+h)/2+.593,cz))return
    if(Math.abs(y-h)>.18*length||Math.min(y,h)<6&&this.water(cx,cz))return
    return {row,x,z,u,v,dx,dz,cx,cz,y,h,length}
  }
  /** Sidings of one tile that run on into the player's formation. */
  joins(i:number,j:number,near:number){
    return yardJoins(this.c,{yards:this.yards,shown:row=>this.sideTrackProfile(row),fouls:([x,z,u,v])=>
      this.envelope.floor((x+u)/2,(z+v)/2,5,Math.hypot(u-x,v-z),-Math.atan2(u-x,v-z))!==-Infinity},i,j,near,d=>roadAxes(this.c,d,false))
  }
  *backgroundTracks(i:number,j:number){
    for(const row of this.yards[key(i,j)]??[]){
      const track=this.sideTrackProfile(row)
      if(track)yield track
    }
  }
  private sidetrack(b:Batch,source:number[]){
    const track=this.sideTrackProfile(source)
    if(!track)return
    const {row,x,z,dx,dz,cx,cz,y,h,length}=track
    const axis=new T.Vector3(dx,h-y,dz),span=axis.length()
    const dir=axis.normalize(),normal=new T.Vector3(dz/length,0,-dx/length)
    const rot=new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(normal,new T.Vector3().crossVectors(dir,normal),dir))
    const box=(material:string,t:number,q:number,level:number,w:number,height:number,l:number,color:number)=>{
      const p=new T.Vector3(cx,(y+h)*.5+level,cz).addScaledVector(dir,t).addScaledVector(normal,q)
      b.add(paving,material,new T.Matrix4().compose(p,rot,new T.Vector3(w,height,l)),color)
    }
    const roof=this.c.track.han&&y>25?underpassRoof(cx,cz):undefined
    drawSidetrackBed(b,paving,roof===undefined?this:{ground:()=>roof},row,y,h)
    // Contact wire and headspan. The two ends of every span share
    // the adjacent track elevation, even on sloped or curved sections.
    box('steel',0,0,5.19,.044,.044,span+.05,0x443d34)
    box('steel',0,0,5.98,.039,.042,span+.05,0x3a3734)
    const droppers=Math.ceil(span/5)
    for(let n=0;n<droppers;n++)box('steel',((n+.5)/droppers-.5)*span,0,5.58,.028,.79,.028,0x46443f)
    if(span>6&&!underPortals(cx,cz)){
      // Try either shoulder, then the narrower gap in a parallel yard.
      for(const q of [2.32,-2.32,2,-2]){
        const side=Math.sign(q),px=x+normal.x*q,pz=z+normal.z*q
        if(this.envelope.floor(px,pz,1.52,1.52,0)!==-Infinity||!sidetrackMastClear(this.yards,px,pz)||onPlatform(this.c,px,pz)||onIsland(this.c,px,pz)||onSuwonIsland(this.c,px,pz))continue
        box('base',-span/2,q,3.44,.21,6.52,.21,0x979a95)
        for(const level of [2.1,5.3,6.58])box('base',-span/2,q,level,.252,.092,.252,0x60605a)
        box('cement',-span/2,q,.73,.42,1.12,.42,0x938f84)
        box('cement',-span/2,q-side*.22,.12,.98,.32,.74,0x8c8980)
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
    if(Math.abs(z-7750)<224&&Math.abs(x-anyangX(z))<35)return 1
    return coverAt(this.cover,x,z)
  }
  water(x:number,z:number){return this.type(x,z)===1}
  wooded(x:number,z:number){return this.type(x,z)===2}
  /** On the raised bed of tracks other than the player's. */
  yard(x:number,z:number){return !sidetrackMastClear(this.yards,x,z,2.6)||guroRightOfWay(this.c,x,z)}
  // The road renderer indexes only resident tiles. Check the source segments
  // here so even distant crowns and the first tile loaded obey the same mask.
  // roads.py splits at 48 m, with a maximum 34 m carriageway. Allow for
  // rounding and divided road offsets when looking up midpoint owners.
  plantingClear(x:number,z:number,width:number){
    // Includes the maximum random stretch and bend in the foliage atlas.
    const radius=.63*width
    for(let i=Math.floor((x-radius)/16);i<=Math.floor((x+radius)/16);i++)
      for(let j=Math.floor((z-radius)/16);j<=Math.floor((z+radius)/16);j++)
        if(this.water(i*16+8,j*16+8))return false
    return this.railPierClear(x,z,radius+.4)
  }
  /** Direction and surface of a level road on the ground at a point. */
  street(x:number,z:number):{yaw:number;y:number}|undefined{
    if(!this.roadSurface)return
    let best=-.8,out:{yaw:number;y:number}|undefined
    for(let i=Math.floor((x-50)/250);i<=Math.floor((x+50)/250);i++)
      for(let j=Math.floor((z-50)/250);j<=Math.floor((z+50)/250);j++)
        for(const row of corrected(this.roads[key(i,j)]??[])){
          const [a,b,u,v,w=4,bridge]=row
          if(w<6||bridge||campusLinks.has(row))continue
          const dx=u-a,dz=v-b,t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
          const inside=w*.5-Math.sqrt((x-a-dx*t)**2+(z-b-dz*t)**2)-1.6
          if(inside<=best)continue
          const grade=this.roadSurface.profile(row),y=grade.a+(grade.b-grade.a)*t
          best=inside
          const rise=Math.abs(grade.b-grade.a)/(Math.sqrt(dx*dx+dz*dz)||1)
          out=grade.upper||grade.overpass||rise>.06||Math.abs(y-this.ground(x,z))>2.4?undefined:{yaw:Math.atan2(dx,dz),y}
        }
    return out
  }
  /** Below or on a bridge of a road. */
  overpass(x:number,z:number){
    for(let i=Math.floor((x-50)/250);i<=Math.floor((x+50)/250);i++)
      for(let j=Math.floor((z-50)/250);j<=Math.floor((z+50)/250);j++)
        for(const row of corrected(this.roads[key(i,j)]??[])){
          const [a,b,u,v,w=4,bridge]=row
          const dx=u-a,dz=v-b,t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
          if(Math.sqrt((x-a-dx*t)**2+(z-b-dz*t)**2)>w*.5+2)continue
          if(bridge)return true
          const grade=this.roadSurface?.profile(row)
          if(grade?.upper||grade?.overpass)return true
        }
    return false
  }
  // Also keep support columns out of service tracks in the yard overlay.
  railPierClear(x:number,z:number,radius:number,ignorePaths=false){
    const reach=radius+50
    for(let i=Math.floor((x-reach)/250);i<=Math.floor((x+reach)/250);i++){
      for(let j=Math.floor((z-reach)/250);j<=Math.floor((z+reach)/250);j++){
        const k=key(i,j)
        for(const rows of [this.roads[k],this.yards[k]]){
          if(!rows)continue
          for(const row of radius<=close?near(rows,x,z):rows){
            const [a,b,u,v,w=4]=row
            if(ignorePaths&&!row[6]&&campusLinks.has(row))continue
            const dx=u-a,dz=v-b
            const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1)))
            if((x-a-dx*t)**2+(z-b-dz*t)**2<(w*.5+radius)**2)return false
          }
        }
      }
    }
    return true
  }
  private root(x:number,z:number,width:number){
    if(this.c.line?.code==='K7'&&ttukseomPaved(x,z))return
    if((this.c.line?.code==='Kc'||this.c.line?.code==='K3')&&oksuPath(x,z))return
    if(this.c.line?.code==='Ka'&&gyeyangPlot(x,z))return
    const span=1.26*width
    if(!this.plantingClear(x,z,width)||this.envelope.floor(x,z,span,span,0)!==-Infinity)return
    const y=pavement(this,x,z)
    if(y>=6||y>.5&&this.c.line?.code==='Ke'&&tidalGrove(x,z,.63*width))return y
  }
  private plant(b:Batch,x:number,z:number,height:number,width:number,seed:()=>number,shade=false){
    const y=this.root(x,z,width)
    if(y===undefined)return
    tree(b,x,y,z,height,seed,width,true)
    if(shade)soilShade(b,this,x,y,z,width)
  }
  // ITX cab xd6NO3G6Lh8 (1400 s). Broken canopy on the slopes, lower
  // thickets in the gaps. Keep the same dominant trees through LOD changes.
  private forest(b:Batch,i:number,j:number,near:boolean){
    const k=key(i,j)
    let crowns=this.crowns.get(k)
    if(!crowns){
      crowns=[]
      const seed=random(i*1943-j*2743)
      for(let a=0;a<12;a++)for(let d=0;d<12;d++){
        const x=(i+(a+seed())/12)*250,z=(j+(d+seed())/12)*250
        if(this.type(x,z)!==2)continue
        const canopy=.5+.24*Math.sin(x*.047+z*.012)+.26*Math.sin(z*.08-x*.026)
        const h=7.6+canopy*5.1+seed()*4.5,w=h*(.74+seed()*.38)
        const y=this.root(x,z,w),salt=seed()*4294967296
        if(y!==undefined)crowns.push([x,y,z,h,w,salt])
      }
      this.crowns.set(k,crowns)
    }
    for(const [x,y,z,h,w,salt] of crowns){
      const local=random(salt)
      tree(b,x,y,z,h,local,w,true)
      if(!near)continue
      soilShade(b,this,x,y,z,w)
      const n=Math.floor(h*.21+local())
      const angle=local()*Math.PI*2
      for(let t=0;t<n;t++){
        const r=5.2+local()*6.3,theta=angle+t*2.4+local()*.64
        const tx=x+r*Math.cos(theta),tz=z+r*Math.sin(theta)
        if(this.type(tx,tz)!==2)continue
        const height=h*(.42+local()*.45)
        this.plant(b,tx,tz,height,height*(.7+local()*.48),local,true)
        if(local()<.38)this.plant(b,(tx+x)*.5,(tz+z)*.5,1.9+local()*2.8,3+local()*2.7,local)
      }
    }
  }
  private grove(b:Batch,i:number,j:number,seed:()=>number){
    this.forest(b,i,j,true)
    woodland(this.woodland,this.cover,i,j,(x,z,h,w,rng)=>this.plant(b,x,z,h,w,rng,true))
    unyeonWoods(i,j,(x,z,h,w,rng)=>this.wooded(x,z)&&this.plant(b,x,z,h,w,rng))
    // The upper walk crosses the buried tracks. Plant on the actual
    // hillside only where soil covers the tunnel, never on the exposed slab.
    if(this.c.closedCircuit&&i===23&&(j===3||j===4)){
      const rng=random(209+j)
      for(let z=j===3?954:1000;z<(j===3?1000:1100);z+=4){
        for(const side of [-1,1]){
          const v=z+rng()*3.7
          const east=side<0?-3+rng()*4:9+rng()*10
          const u=east-campusOffset(0,v),y=this.ground(u,v)
          const tall=side>0&&rng()<.36,w=tall?4.8:2.2+rng()*1.7
          if(y<30.9||!this.plantingClear(u,v,w)||this.onTrack(u,v,w,w,0)||
            (this.roofAt?.(u,v)??-Infinity)>-Infinity||this.envelope.floor(u,v,w,w,0)>y-1.4)continue
          tree(b,u,y,v,tall?6.7+rng()*2:1.6+rng()*1.4,rng,w,true)
          soilShade(b,this,u,y,v,w)
        }
      }
    }
    // Mixed bare ground and scrub between the mapped field edges and
    // village. Cluster the low brush along ditches, clear of the houses.
    if(i>=29&&i<=33&&j>=-210&&j<=-207){
      const lots=this.hamlet??=jeongokLots(this.cover,this.roads)
      for(let u=0;u<24;u++)for(let v=0;v<24;v++){
        const x=(i+(u+seed())/24)*250,z=(j+(v+seed())/24)*250
        const band=Math.sin((x-z*.16)*.092)+Math.sin(z*.17)*.31
        if(band<.79||seed()<.41||this.type(x,z)!==0)continue
        if(lots.some(([a,c])=>Math.abs(a-x)<17&&Math.abs(c-z)<17)||Math.hypot(x-7648,z+51480)<66)continue
        for(let k=-1;k<=1;k++){
          const tx=x+seed()*3-1.5,tz=z+3.1*k
          if(this.type(tx,tz)!==0)continue
          const height=seed()<.14?4.8+seed()*4:1.6+seed()*2.4
          this.plant(b,tx,tz,height,2.5+seed()*2.8,seed,k===0)
        }
      }
    }
    for(let u=0;u<24;u++)for(let v=0;v<24;v++){
      const x=(i+(u+seed())/24)*250,z=(j+(v+seed())/24)*250
      if(this.type(x,z)!==4||seed()>=.37||this.type(x+8,z-11)===0)continue
      for(let n=0;n<3;n++){
        const tx=x+seed()*7-3.5,tz=z+seed()*6-3
        if(this.type(tx,tz)===4)this.plant(b,tx,tz,1.3+seed()*2,2.3+seed()*2.4,seed,n===0)
      }
    }
  }
  get backgroundTowers(){return this.towers}
  get buildingRoads(){return this.roads}
  private raw(i:number,j:number){
    const x=Math.floor(i/64),z=Math.floor(j/64)
    const u=i-x*64,v=j-z*64
    // The last row and column are shared with neighbouring DEM tiles.
    // Only fall back to them when a neighbouring tile is absent.
    return this.raster[key(x,z)]?.[v*65+u]??
      (u===0?this.raster[key(x-1,z)]?.[v*65+64]:undefined)??
      (v===0?this.raster[key(x,z-1)]?.[64*65+u]:undefined)??
      (u===0&&v===0?this.raster[key(x-1,z-1)]?.[65*65-1]:undefined)??0
  }
  private level(i:number,j:number){return this.cut.get(key(i,j))??this.raw(i,j)}
  // The road profile is solved against the original railway cut. Sample
  // the excavated 32 m mesh once per vertex, including shared tile edges.
  private terrainNode(i:number,j:number){
    const id=i*65536+j
    let h=this.terrainNodes.get(id)
    if(h===undefined){
      const x=i*32,z=j*32
      const base=this.roadBase(x,z)
      h=this.roadSurface!.cut(x,z,oksuGround(this.c,x,z,riverBed(this.c,x,z,base)))
      this.terrainNodes.set(id,h)
    }
    return h
  }
  ground(x:number,z:number){
    if(!this.roadSurface)return this.roadBase(x,z)
    if(this.c.closedCircuit&&onHanyangHill(x,z)){
      const a=Math.floor(x/hillGrid)*hillGrid,b=Math.floor(z/hillGrid)*hillGrid
      const u=(x-a)/hillGrid,v=(z-b)/hillGrid
      const node=(x:number,z:number)=>hillLevel(x,z,this.coarseGround(x,z))
      if(!u&&!v)return node(a,b)
      const right=node(a+hillGrid,b),bottom=node(a,b+hillGrid)
      return u+v<=1?(1-u-v)*node(a,b)+u*right+v*bottom:
        (u+v-1)*node(a+hillGrid,b+hillGrid)+(1-v)*right+(1-u)*bottom
    }
    return this.coarseGround(x,z)
  }
  private coarseGround(x:number,z:number){
    const i=Math.floor(x/32),j=Math.floor(z/32),u=x/32-i,v=z/32-j
    if(!u&&!v)return this.terrainNode(i,j)
    // PlaneGeometry splits each cell on the (i+1,j)–(i,j+1) diagonal.
    const right=this.terrainNode(i+1,j),bottom=this.terrainNode(i,j+1)
    return u+v<=1
      ?(1-u-v)*this.terrainNode(i,j)+u*right+v*bottom
      :(u+v-1)*this.terrainNode(i+1,j+1)+(1-v)*right+(1-u)*bottom
  }
  roadBase(x:number,z:number){
    const i=Math.floor(x/64),j=Math.floor(z/64),u=x/64-i,v=z/64-j
    return mix(mix(this.level(i,j),this.level(i+1,j),u),mix(this.level(i,j+1),this.level(i+1,j+1),u),v)
  }
  /** `tunnelFrame` of a vertex of the terrain, for `excludeTunnel`. */
  private mask(x:number,z:number):[number,number,number]{
    if(this.c.closedCircuit&&onHanyangHill(x,z)&&z>954&&z<1248){
      // Mask the buried part of both platforms, leaving the roof garden.
      const span=z<1034?6.4:10.3
      return [campusOffset(x,z)*6.4/span,22.48,1]
    }
    const q=x%32||z%32?undefined:this.tunnelNodes.get(x/32*65536+z/32)
    return q?[q.x,q.y,q.inside]:[0,0,-10]
  }
  /** Whether the terrain has a hole here, as `excludeTunnel` cuts it. */
  open(x:number,z:number){
    const size=this.c.closedCircuit&&onHanyangHill(x,z)?hillGrid:32
    const a=Math.floor(x/size)*size,b=Math.floor(z/size)*size,u=(x-a)/size,v=(z-b)/size
    const right=this.mask(a+size,b),bottom=this.mask(a,b+size),lower=u+v<=1
    const corner=lower?this.mask(a,b):this.mask(a+size,b+size)
    const [k,r,s]=lower?[1-u-v,u,v]:[u+v-1,1-v,1-u]
    const inside=k*corner[2]+r*right[2]+s*bottom[2]
    if(inside<=0||
      Math.abs(k*corner[0]+r*right[0]+s*bottom[0])>=6.4)return false
    const y=this.ground(x,z)-(k*corner[1]+r*right[1]+s*bottom[1])
    return y>-.64&&(y<7.32||inside>sky)
  }
  /** The batches that bear a person within `r` metres. */
  *solid(x:number,z:number,r:number){
    for(let i=Math.floor((x-r)/250);i<=Math.floor((x+r)/250);i++)
      for(let j=Math.floor((z-r)/250);j<=Math.floor((z+r)/250);j++){
        const k=key(i,j),street=this.streets.get(k),deck=this.decks.get(k)
        if(street)yield street.group
        if(deck)yield deck.pavement.group
        if(deck)yield deck.street.group
      }
  }
  private mesh(i:number,j:number){
    const geometry=new T.PlaneGeometry(size,size,128,128)
    geometry.rotateX(-Math.PI/2)
    if(this.c.closedCircuit&&i===1&&j===0)refineHanyang(geometry)
    const pos=geometry.attributes.position
    const frame=new T.BufferAttribute(new Float32Array(pos.count*3),3)
    for(let n=0;n<pos.count;n++){
      const x=(i+.5)*size+pos.getX(n),z=(j+.5)*size+pos.getZ(n)
      pos.setY(n,this.ground(x,z))
      frame.setXYZ(n,...this.mask(x,z))
    }
    geometry.setAttribute('tunnelFrame',frame)
    geometry.computeVertexNormals()
    const material=new T.MeshStandardMaterial({color:0x556344,roughness:1})
    // Retain satellite colours at distance. Near the railway use two world
    // scales so the same tuft does not recur along a visible tile boundary.
    if(!this.grain){
      const grain=this.grain=this.kit.keep(new T.TextureLoader().load('./materials/sparse_grass_diff_1k.jpg'))
      grain.wrapS=grain.wrapT=T.RepeatWrapping
      grain.anisotropy=4
    }
    const mask=landMask(shoreCover(this.cover),i,j)
    material.onBeforeCompile=shader=>{
      excludeTunnel(shader)
      shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)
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
    const texture=new T.TextureLoader().load('./data/satellite/'+i+'_'+j+'.webp',()=>{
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
            this.plant(b,x,z,h,h*.64+2.5,seed)
          }
        }
      }
    }
    // Only the entering row of 250 m cells needs new terrain and road tests.
    // Discard cells beyond the skyline when the camera moves.
    const visible=new Map<string,Crown[]>()
    for(let i=u-9;i<=u+9;i++)for(let j=v-9;j<=v+9;j++){
      if(Math.max(Math.abs(i-u),Math.abs(j-v))>2){
        this.forest(b,i,j,false)
      }
      const k=key(i,j),crowns=this.crowns.get(k)
      if(crowns)visible.set(k,crowns)
      for(const [a,d,w,l,yaw,h] of this.towers[k]??[]){
        tower([a,d,w,l,yaw,h])
      }
    }
    this.crowns=visible
  }
  // Decks and approach streets must change detail on the same 250 m
  // boundary. Building tiles are 176 m wide and do not share that edge.
  private bridgeSpans(u:number,v:number){
    const roads=this.spans=new Batch(this.c,this.kit,'Distant bridge decks')
    const surface='Seoul distant deck'
    if(!this.kit.has(surface)){
      const material=new T.MeshStandardMaterial({roughness:.92})
      material.customProgramCacheKey=()=> 'seoul-distant-deck'
      material.onBeforeCompile=shader=>{
        shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)
      }
      this.kit.set(surface,material)
    }
    const grade=roadGrade(this.c,this,this.envelope,this.roads)
    const reach=corridorReach(prefs.quality==='low'||prefs.weather!=='clear')
    for(let i=u-reach;i<=u+reach;i++)for(let j=v-reach;j<=v+reach;j++){
      if(Math.max(Math.abs(i-u),Math.abs(j-v))<=2)continue
      for(const row of this.roads[key(i,j)]??[]){
        const [x,z,a,d,w,bridge]=row
        if(!bridge||w<7||farBridgeDeck(row,this.c))continue
        const angle=Math.atan2(a-x,d-z)
        const banghwa=this.c.line.code==='Ke'?banghwaDeck(row):undefined
        const {a:from,b:to,upper}=distantProfile(this,grade,row)
        const length=Math.hypot(a-x,d-z),cx=(x+a)/2,cz=(z+d)/2,top=(from+to)/2
        const mat=new T.Matrix4().makeRotationFromEuler(new T.Euler(Math.atan2(from-to,length),angle,0,'YXZ'))
        mat.scale(new T.Vector3(upper?13.5:w,1.6,Math.hypot(length,from-to)+2)).setPosition(cx,top-.8,cz)
        roads.add(paving,surface,mat,0x5b5c5e)
        if(!banghwa?.truss&&(!upper||cz<3900||cz>4780)&&this.envelope.floor(cx,cz,w,5,-angle)===-Infinity){
          const foot=this.ground(cx,cz)-1
          if(foot<top-1.5)roads.block(surface,cx,(top-1.5+foot)/2,cz,w*.58,top-1.5-foot,2,0x868278,angle)
        }
      }
    }
    this.scene.add(roads.finish().group)
  }
  update(x:number,z:number,active:boolean,time:number,mode:LightMode='day',extent?:readonly [number,number],d?:number){
    const u=Math.floor(x/250),v=Math.floor(z/250)
    const token=key(u,v)+active+corridorReach(prefs.quality==='low'||prefs.weather!=='clear')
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
    if(this.spans)this.spans.group.visible=roads||cars
    this.corridor?.update(x,z,active&&prefs.weather==='clear',roads||cars,prefs.quality==='low',mode,extent,d,prefs.roads)
    this.far?.update(x,z,mode,active&&terrain&&prefs.weather==='clear')
    this.power?.update(x,z,active&&terrain)
    this.traffic?.update(x,z,time,active&&cars,this.lanes.values(),changed)
  }
  private stream(x:number,z:number,active:boolean,u:number,v:number){
    const keep=new Set<string>()
    this.changes++
    this.spans?.dispose();this.spans=undefined
    if(active){
      this.bridgeSpans(u,v)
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
        yardPortals(b,i,j,(x,z)=>this.formation(x,z),(x,z)=>this.envelope.floor(x,z,1.2,1.2,0)===-Infinity)
        const deck=new RoadTile(b,this.roads[k]??[],this,this.envelope,this.scene,this.roads,[i,j])
        koreanStalls(b,this,i,j)
        const banks=new Batch(this.c,this.kit,'Fields '+k)
        this.grove(banks,i,j,seed)
        farmStructures(banks,this,this.cover,i,j,this.envelope)
        oksuPark(banks,this,i,j)
        irisGarden(banks,this,i,j,this.envelope)
        const earth=new T.Object3D()
        embankments(this.cover,i,j,(x,z)=>pavement(this,x,z),(x,y,z,yaw,slope,r)=>{
          if(onStreet(this.kit,x,z,.69)||this.envelope.floor(x,z,4.3,2,-yaw)!==-Infinity)return
          earth.position.set(x,y-.09,z);earth.rotation.set(0,yaw,slope,'YXZ')
          earth.scale.set(4.16,.56+r*.11,.87);earth.updateMatrix()
          banks.add(paving,'rubber',earth.matrix,r<.48?0x70603a:0x695934)
          earth.position.y+=.237;earth.scale.set(4.13,.224,.706);earth.updateMatrix()
          banks.add(paving,'rubber',earth.matrix,r<.32?0x79743c:0x666f2e)
          if(r<.058){
            this.plant(banks,x,z,1.3+seed()*2.25,2.3+seed()*3,seed,true)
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
    this.crowns.clear()
    if(vergeLand.get(this.c)===this)vergeLand.delete(this.c)
    this.far?.dispose()
    this.spans?.dispose();this.corridor?.dispose()
    this.power?.dispose()
    this.traffic?.dispose();this.support.dispose()
  }
}
