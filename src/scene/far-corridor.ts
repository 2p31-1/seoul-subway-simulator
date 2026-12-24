import * as T from 'three'
import type {Course} from '../course.ts'
import {sharedRoute} from '../seoul/track-spacing.ts'
import {spans} from './bridges.ts'
import {hanBridgeModels} from './far-bridges.ts'
import {gyeongwonExtra} from './gyeongwon-yard.ts'
import {guroBounds,guroJunctionLayout,guroUpperRoad} from './guro-junction.ts'
import {guroLayout} from './guro-yard.ts'
import {hanLayout,hanSiding} from './han.ts'
import {farBridgeDeck} from './han-crossings.ts'
import type {LightMode} from './materials.ts'
import {railDecks} from './rail-ground.ts'
import {corrected,type RoadGrade,type Roads} from './road-grade.ts'
import type {SeoulLand} from './seoul-land.ts'
import {skylineFog} from './seoul-landmarks.ts'
import {gapAt,sidingAt} from './way.ts'
import {yeongdeungpoLayout} from './yeongdeungpo.ts'
import {yongsanNorthAxes} from './yongsan-north-yard.ts'

// Four vertices share the carriageway, edge lines and lane paint. The
// fields are lateral metres, half-width (negative gauge for rail), road
// chainage and signed lane count. Positive counts have a yellow divider.
const paint=`
  float lateral=abs(corridor.x);
  float width=corridor.y;
  float pixel=max(.01,fwidth(corridor.x));
  vec3 surface;
  vec3 lamps=vec3(0.);
  if(width>0.){
    float laneCount=max(1.,abs(corridor.w));
    float pitch=(2.*width-.62)/laneCount;
    float edge=abs(lateral-width+.31);
    float lane=abs(fract((corridor.x+width-.31)/pitch+.5)-.5)*pitch;
    float dash=step(fract(corridor.z),.45);
    float broken=mix(dash,.45,smoothstep(.2,.65,fwidth(corridor.z)));
    float line=max(1.-smoothstep(.02,.085+pixel*.59,edge),
      (1.-smoothstep(.02,.085+pixel*.59,lane))*broken);
    vec3 colour=vec3(.52,.51,.47);
    if(corridor.w>1.&&lateral<.25*pitch){
      line=1.-smoothstep(.02,.085+pixel*.59,lateral);
      colour=vec3(.52,.34,.046);
    }
    surface=vec3(.151,.167,.185);
    if(lateral>width)surface=vec3(.36,.345,.30);
    else if(width>=3.)surface+=colour*line*min(1.,.22/pixel);
    if(width>=3.&&corridorLight<1.){
      // Approximate the pools of light along the outside pavement.
      // Chainage is in dash periods, so the 4-period rhythm extends
      // across adjacent OSM segments and material tile boundaries.
      float along=fract(.25*corridor.z)-.5;
      float curb=corridor.x-width+.74;
      float pool=exp2(-56.*along*along-.064*curb*curb);
      float point=exp2(-950.*along*along-1.4*curb*curb);
      lamps=vec3(.106,.077,.048)*(pool+1.35*point*min(1.,1.8/pixel))*(1.-corridorLight);
    }
  }else if(width<0.){
    float rail=1.-smoothstep(.05,.10+pixel*.55,abs(lateral+(width-.067)*.5));
    surface=mix(vec3(.19,.155,.126),vec3(.098,.076,.062),smoothstep(1.08,1.86,lateral));
    surface-=vec3(.12,.099,.076)*rail*min(1.,.32/pixel);
  }else{
    surface=corridor.x>0.?vec3(.13,.119,.099):vec3(.106,.112,.072);
  }
  diffuseColor.rgb=surface*corridorLight+lamps;
`

// The detailed ballast uses the normal track fog, which is stronger
// than skyline haze. Keep that optical depth near the handoff and
// fade into the terrain shader so remote yards don't turn silver.
const corridorFog=`
  #if defined(USE_FOG) && defined(FOG_EXP2)
    vec3 railColour=gl_FragColor.rgb;
  #endif
  ${skylineFog}
  #if defined(USE_FOG) && defined(FOG_EXP2)
    if(corridor.y<0.&&vFogDepth<1600.){
      float depth=min(vFogDepth,750.)*fogDensity;
      vec3 local=mix(railColour,fogColor,1.-exp(-depth*depth));
      gl_FragColor.rgb=mix(local,gl_FragColor.rgb,smoothstep(700.,1600.,vFogDepth));
    }
  #endif
`

type Section={x:number,y:number,z:number,rx:number,rz:number}
type Land=Pick<SeoulLand,'ground'|'water'|'backgroundTracks'|'railPierClear'>
type Extent=readonly [number,number]
const section=(x:number,y:number,z:number,rx:number,rz:number):Section=>({x,y,z,rx,rz})

// Four vertices per quad. The index buffer is immutable between tile
// changes, and a camera move in the same tile does not touch the GPU.
class Ribbons{
  data:number[]=[]
  private corner(p:Section,q:number,y:number,u:number,v:number,chain=0,lanes=0){
    this.data.push(p.x+q*p.rx,y,p.z+q*p.rz,u,v,chain,lanes)
  }
  surface(a:Section,b:Section,r:number,mark:number,lo=0,hi=0,lanes=0){
    this.corner(a,-r,a.y,-r,mark,lo,lanes);this.corner(a,r,a.y,r,mark,lo,lanes)
    this.corner(b,-r,b.y,-r,mark,hi,lanes);this.corner(b,r,b.y,r,mark,hi,lanes)
  }
  shoulders(land:Land,a:Section,b:Section,r:number,deck=false){
    for(const sign of [-1,1]){
      for(const p of [a,b]){
        const q=sign*r
        const toe=deck?q:q+sign*(r<3?1.25:.46)
        const foot=deck?p.y-1.15:Math.min(p.y-.32,land.ground(p.x+toe*p.rx,p.z+toe*p.rz)-.6)
        this.corner(p,q,p.y,deck?1:-1,0)
        this.corner(p,toe,foot,deck?1:-1,0)
      }
    }
  }
  pier(land:Land,p:Section,checked=false){
    const foot=land.ground(p.x,p.z)-1
    if(p.y-foot<1.4||!checked&&!land.railPierClear(p.x,p.z,1.3))return
    for(const q of [p,section(p.x,p.y,p.z,p.rz,-p.rx)]){
      for(const side of [-1,1]){
        this.corner(q,side,p.y-.1,1,0)
        this.corner(q,side,foot,1,0)
      }
    }
  }
}

class Layer{
  private mesh:T.Mesh<T.BufferGeometry,T.MeshBasicMaterial>
  private buffer?:T.InterleavedBuffer
  constructor(scene:T.Scene,material:T.MeshBasicMaterial,name:string){
    this.mesh=new T.Mesh(new T.BufferGeometry(),material)
    this.mesh.name=name
    this.mesh.frustumCulled=false
    this.mesh.visible=false
    scene.add(this.mesh)
  }
  show(value:boolean){this.mesh.visible=value&&!!this.mesh.geometry.drawRange.count}
  upload(parts:Ribbons[]){
    const count=parts.reduce((n,p)=>n+p.data.length,0)
    if(count&&(!this.buffer||this.buffer.array.length<count)){
      const capacity=2**Math.ceil(Math.log2(count/28))
      const vertices=new Float32Array(capacity*28)
      const faces=capacity*4>65535?new Uint32Array(capacity*6):new Uint16Array(capacity*6)
      for(let i=0,j=0;i<faces.length;i+=6,j+=4){
        faces[i]=j;faces[i+1]=j+1;faces[i+2]=j+2
        faces[i+3]=j+2;faces[i+4]=j+1;faces[i+5]=j+3
      }
      this.mesh.geometry.dispose()
      const g=this.mesh.geometry=new T.BufferGeometry()
      this.buffer=new T.InterleavedBuffer(vertices,7).setUsage(T.DynamicDrawUsage)
      g.setAttribute('position',new T.InterleavedBufferAttribute(this.buffer,3,0))
      g.setAttribute('sectionData',new T.InterleavedBufferAttribute(this.buffer,4,3))
      g.setIndex(new T.BufferAttribute(faces,1))
    }
    if(count&&this.buffer){
      let offset=0
      for(const part of parts){
        this.buffer.array.set(part.data,offset)
        offset+=part.data.length
      }
      this.buffer.clearUpdateRanges()
      this.buffer.addUpdateRange(0,count)
      this.buffer.needsUpdate=true
    }
    this.mesh.geometry.setDrawRange(0,count*6/28)
  }
  dispose(){
    this.mesh.removeFromParent()
    this.mesh.geometry.dispose()
  }
}

// Keep the same split points as the operating line. In particular do not
// bridge across short tunnel portals between two open surface sections.
export function openCuts(c:Course,a:number,b:number){
  const cuts=[a]
  for(const [d] of c.track.zones)if(a<d&&d<b)cuts.push(d)
  cuts.push(b)
  const runs:[number,number][]=[]
  for(let i=1;i<cuts.length;i++){
    const p=cuts[i-1],q=cuts[i]
    if(q-p<.0001)continue
    if((c.track.zones.findLast(([d])=>d<=(p+q)/2)??c.track.zones[0])[1]===0)runs.push([p,q])
  }
  return runs
}

function distinct(axes:number[],branches:number[]){
  for(const x of branches)if(axes.every(q=>Math.abs(x-q)>.03))axes.push(x)
  return axes
}

export function corridorAxes(c:Course,d:number){
  const north=yongsanNorthAxes(c,d)
  if(north)return distinct([0,3.86],north)
  const han=hanLayout(c,d)
  // Keep indices 0 and 1 on the same two through roads in either
  // direction even as the Han crossing fans out to six distinct axes.
  if(han)return distinct([0,han.gap],[...han.positions,...hanSiding(c,d)])
  if(sharedRoute(c,d))return [0]
  if(c.line.code.startsWith('K1')){
    const guro=guroLayout(c,d)
    if(guro)return distinct([0,guro.gap],guro.positions)
    const s=c.nearest(d)
    if(s.stop.code==='139'&&Math.abs(s.d-d)<475&&Number(s.platform)){
      const roads=yeongdeungpoLayout(c,s,d)
      return distinct([0],roads)
    }
  }
  const gap=gapAt(c,d)
  const side=sidingAt(c,d)
  const axes=Math.abs(side)>.03?[0,gap,side,gap-side]:[0,gap]
  return distinct(axes,gyeongwonExtra(c,d))
}

function cross(c:Course,d:number){
  const p=c.frame(d),side=c.layoutSign(d)
  return corridorAxes(c,d).map(x=>({...section(p.x-x*p.dz*side,p.y-.19,p.z+x*p.dx*side,-p.dz,p.dx),offset:x}))
}

// A yard branch may begin or end between two samples. Match the
// continuing roads by their lateral position, and only merge a taper
// into a nearby road. A stub ending beside a platform stops there.
type Axes=ReturnType<typeof cross>
function connect(prev:Axes,next:Axes,draw:(p:Section,q:Section)=>void){
  draw(prev[0],next[0])
  if(prev[1]||next[1])draw(prev[1]??prev[0],next[1]??next[0])
  if(prev.length<=2&&next.length<=2)return
  if(prev.length===next.length&&prev.every((p,k)=>Math.abs(p.offset-next[k].offset)<2.5)){
    for(let i=2;i<prev.length;i++)draw(prev[i],next[i])
    return
  }
  const nearest=(r:Axes,p:Axes[number])=>r.reduce((a,b)=>
    Math.abs(p.offset-a.offset)<Math.abs(p.offset-b.offset)?a:b)
  const matched=new Set<number>()
  for(const p of prev.slice(2)){
    const q=nearest(next,p)
    if(Math.abs(p.offset-q.offset)>2.5)continue
    draw(p,q)
    matched.add(q.offset)
  }
  for(const q of next.slice(2)){
    if(matched.has(q.offset))continue
    const p=nearest(prev,q)
    if(Math.abs(p.offset-q.offset)<=2.5)draw(p,q)
  }
}

function straight(x:number,z:number,y:number,u:number,v:number,h:number,overlap:number){
  const length=Math.hypot(u-x,v-z)
  const dx=(u-x)/length,dz=(v-z)/length,dy=(h-y)/length
  return [section(x-overlap*dx,y-overlap*dy,z-overlap*dz,-dz,dx),
          section(u+overlap*dx,h+overlap*dy,v+overlap*dz,-dz,dx)] as const
}

type Crossing={a:number,b:number,dedicated:boolean,support:'near'|'separate'|'deck'}
class RailStrip{
  private c:Course
  private land:Land
  private rivers:Crossing[]
  private generation=0
  private decks:ReturnType<typeof railDecks>
  private fork:ReturnType<typeof guroBounds>
  private abutments:number[]
  private cache=new Map<number,Ribbons>()
  constructor(c:Course,land:Land){
    this.c=c;this.land=land
    const water=spans(c),models=new Set(hanBridgeModels(c,water).values())
    this.rivers=water.map(s=>({a:s.a,b:s.b,dedicated:models.has(s),support:'near'}))
    this.decks=railDecks(c)
    this.fork=guroBounds(c)
    this.abutments=[...this.rivers.flatMap(s=>[s.a,s.b]),...this.decks.flatMap(s=>[s.a,s.z])]
    if(this.fork)this.abutments.push(this.fork.a,this.fork.b)
  }
  // Rivers owns the detailed structure, FarBridges supplies entire
  // silhouettes outside that range. Other crossings keep a simple deck.
  // Invalidate just the slices that overlap a changing bridge.
  selectBridges(d:number|undefined,models:boolean){
    for(const r of this.rivers){
      const support=d===undefined||r.a<d+2160&&r.b>d-2160?'near':r.dedicated&&models?'separate':'deck'
      if(r.support===support)continue
      r.support=support
      for(const key of this.cache.keys())if(key<r.b&&key+60>r.a)this.cache.delete(key)
      this.generation++
    }
    return this.generation
  }
  // The two legs curve independently and cross on different levels.
  // Use the same five-metre world-space chords and midpoint ownership
  // as the detailed junction, including the non-monotonic triangle.
  private guro(out:Ribbons,a:number,b:number,width:number){
    const j=this.fork
    if(!j)return
    const {roads:fork,beyond,clear}=guroJunctionLayout(this.c,j),roads=a>=j.b||b<=j.a?beyond:[...fork,...beyond]
    for(const {id,nodes} of roads){
      if(id===j.player)continue
      for(let i=1;i<nodes.length;i++){
        const u=nodes[i-1],v=nodes[i],t=(u.t+v.t)*.5
        const d=j.start+this.c.dir*t
        if(d<a||d>=b)continue
        const [p,q]=straight(u.p.x,u.p.z,u.p.y-.19,v.p.x,v.p.z,v.p.y-.19,.04)
        const deck=guroUpperRoad(id,t)
        out.surface(p,q,1.87,-width)
        out.shoulders(this.land,p,q,1.87,deck)
        if(deck&&i%6===0&&clear(u.p,10,u.p.y-1.7,1.48,id))out.pier(this.land,p,true)
      }
    }
  }
  private slice(a:number,b:number){
    const out=new Ribbons(),c=this.c
    const width=c.line.train.gauge||1.435
    for(const [start,end] of openCuts(c,a,b)){
      this.guro(out,start,end,width)
      let prev=cross(c,start)
      for(let d=start;d<end;){
        let finish=Math.min(d+10,end)
        for(const cut of this.abutments)if(cut>d&&cut<finish)finish=cut
        const mid=(d+finish)/2
        const next=cross(c,finish)
        const fork=this.fork&&mid>=this.fork.a&&mid<this.fork.b?this.fork:undefined
        const river=this.rivers.find(s=>s.a<=mid&&mid<s.b)
        const deck=fork?guroUpperRoad(fork.player,(mid-fork.start)*c.dir):
          river?.support==='deck'||this.decks.some(s=>s.a<=mid&&mid<s.z)
        const draw=(p:Section,q:Section)=>{
          out.surface(p,q,1.87,-width)
          if(river?.support!=='near'){
            out.shoulders(this.land,p,q,1.87,deck)
            if(deck&&Math.floor(d/30)!==Math.floor(finish/30))out.pier(this.land,q)
          }
        }
        if(fork)draw(prev[0],next[0])
        else if(river?.support!=='separate')connect(prev,next,draw)
        prev=next
        d=finish
      }
    }
    return out
  }
  bands([a,b]:Extent,low:boolean){
    const c=this.c
    const chunks:Ribbons[]=[],keep=new Map<number,Ribbons>()
    const range=low?2100:2880
    const start=c.stations[0].d-c.stations[0].half
    const last=c.stations[c.stations.length-1]
    const end=last.d+last.half
    for(const [lo,hi] of [[a-range,a],[b,b+range]]){
      for(let d=lo;d<hi;d+=60){
        if(d+60<=start||d>=end)continue
        const part=this.cache.get(d)??this.slice(Math.max(d,start),Math.min(d+60,end))
        if(part.data.length)chunks.push(part)
        keep.set(d,part)
      }
    }
    this.cache=keep
    return chunks
  }
}

export const corridorReach=(low:boolean)=>low?9:12

// The outer rings can reach beyond RoadGrade's solved graph. Continue
// at shared nodes and keep the original approach lift in the DEM fallback.
export function distantProfile(land:Pick<Land,'ground'>,grade:RoadGrade,row:number[]){
  const known=grade.known(row)
  if(known)return known
  const [x,z,u,v]=row
  const a=grade.knownHeight(x,z)??land.ground(x,z)+.14+(row[14]??0)*.1
  const b=grade.knownHeight(u,v)??land.ground(u,v)+.14+(row[15]??0)*.1
  return {a,b,upper:false,overpass:false,roof:-Infinity}
}

// Only 5×5 road cells are fully modelled. Use their original OSM axes,
// common height solution and exact footprint cuts for the outer rings.
// A cached cell is reused when the camera advances to the next street.
type RoadCell={road:Ribbons[],yard?:Ribbons}
class Streets{
  private c:Course
  private land:Land
  private roads:Roads
  private grade:RoadGrade
  private cache=new Map<string,RoadCell>()
  constructor(c:Course,land:Land,roads:Roads,grade:RoadGrade){
    this.c=c;this.land=land;this.roads=roads;this.grade=grade
  }
  private cell(i:number,j:number,key:string,layers:number,yards:boolean){
    const result:RoadCell=this.cache.get(key)??{road:[]}
    const land=this.land
    const old=result.road.length
    while(result.road.length<layers)result.road.push(new Ribbons())
    const rows=this.roads[key]
    if(rows&&old<layers)for(const row of corrected(rows)){
      const [x,z,u,v,w,bridge,forward,back,freeway]=row
      const level=freeway||w>=10?0:w>=6||bridge?1:2
      if(level<old||level>=layers)continue
      // The large bridges remain owned by the dedicated Han models
      // or the medium-distance deck pass. Never draw a duplicate slab.
      if(bridge&&w>=7||farBridgeDeck(row,this.c))continue
      const length=Math.hypot(u-x,v-z)
      if(length<1)continue
      const {a,b,roof,overpass}=distantProfile(land,this.grade,row)
      const cx=(x+u)/2,cz=(z+v)/2
      if(!bridge&&!freeway&&(a+b)/2<6.3&&land.water(cx,cz))continue
      if(roof>Math.min(a,b)-.7&&roof<Math.max(a,b)+9.1-1e-6)continue
      const overlap=Math.min(.35*length,w<6?.9:.21+w*.5*Math.min(.46,Math.max(
        Math.abs(Math.tan((row[12]??0)*.005)),Math.abs(Math.tan((row[13]??0)*.005)))))
      const [p,q]=straight(x,z,a,u,v,b,overlap)
      const draw=result.road[level]
      const paved=w/2+(!freeway&&!bridge&&w>=6?.79:0)
      const chain=(row[10]??0)*.1,period=freeway?12:8
      const lanes=forward&&back?forward+back:-(forward||back||0)
      const mid=(a+b)/2,ground=land.ground(cx,cz)
      const raised=!!bridge||mid-ground>3.25
      const strip=(start:Section,end:Section,from:number,to:number)=>{
        draw.surface(start,end,paved,w/2,(chain+from)/period,(chain+to)/period,lanes)
        draw.shoulders(land,start,end,paved,raised)
      }
      // On an unsurveyed crest the straight chord can disappear into the
      // terrain. Keep both end nodes and only use spare grade for the lift.
      const rise=Math.min(ground+.15-mid,(length*(freeway?.055:w>=6?.085:.115)-Math.abs(a-b))*.5)
      if(!raised&&roof===-Infinity&&rise>.12){
        const top=section(cx,mid+rise,cz,p.rx,p.rz)
        p.y-=rise*2*overlap/length
        q.y-=rise*2*overlap/length
        strip(p,top,-overlap,length/2)
        strip(top,q,length/2,length+overlap)
      }else strip(p,q,-overlap,length+overlap)
      if(raised&&length>12&&!overpass&&roof===-Infinity)draw.pier(land,section(cx,mid,cz,p.rx,p.rz),true)
    }
    if(yards&&!result.yard){
      const yard=result.yard=new Ribbons()
      for(const {x,z,u,v,y,h} of land.backgroundTracks(i,j)){
        const [p,q]=straight(x,z,y+.37,u,v,h+.37,.07)
        yard.surface(p,q,1.81,-1.435)
        yard.shoulders(land,p,q,1.81)
      }
    }
    return result
  }
  bands(u:number,v:number,low:boolean){
    const roads:Ribbons[]=[],yards:Ribbons[]=[]
    const keep=new Map<string,RoadCell>()
    const reach=corridorReach(low)
    for(let i=u-reach;i<=u+reach;i++)for(let j=v-reach;j<=v+reach;j++){
      const r=Math.max(Math.abs(i-u),Math.abs(j-v))
      if(r<=2)continue
      const k=i+','+j
      const layers=r<=(low?4:6)?3:r<=(low?6:9)?2:1
      const drawYards=r<=(low?7:10)
      const cell=this.cell(i,j,k,layers,drawYards)
      keep.set(k,cell)
      for(let n=0;n<layers;n++)roads.push(cell.road[n])
      if(drawYards&&cell.yard)yards.push(cell.yard)
    }
    this.cache=keep
    return {roads,yards}
  }
}

export class FarCorridor{
  private material=new T.MeshBasicMaterial({side:T.DoubleSide})
  private light={value:1}
  private street:Layer
  private yard:Layer
  private track:Layer
  private streets:Streets
  private rail:RailStrip
  private tile=''
  private line=''
  constructor(scene:T.Scene,c:Course,land:Land,roads:Roads,grade:RoadGrade){
    this.street=new Layer(scene,this.material,'Distant streets')
    this.yard=new Layer(scene,this.material,'Distant sidings')
    this.track=new Layer(scene,this.material,'Distant track')
    this.streets=new Streets(c,land,roads,grade)
    this.rail=new RailStrip(c,land)
    this.material.customProgramCacheKey=()=> 'seoul-distant-corridor'
    this.material.onBeforeCompile=shader=>{
      shader.uniforms.corridorLight=this.light
      shader.vertexShader='attribute vec4 sectionData; varying vec4 corridor;\n'+shader.vertexShader.replace(
        '#include <begin_vertex>','#include <begin_vertex>\ncorridor=sectionData;')
      shader.fragmentShader='uniform float corridorLight; varying vec4 corridor;\n'+shader.fragmentShader
        .replace('#include <map_fragment>','{'+paint+'}')
        .replace('#include <fog_fragment>',corridorFog)
    }
  }
  update(x:number,z:number,active:boolean,roads:boolean,low:boolean,mode:LightMode,extent?:Extent,
         distance?:number,bridgeModels=roads){
    this.light.value=mode==='night'?.18:mode==='dusk'?.55:1
    if(active){
      const i=Math.floor(x/250),j=Math.floor(z/250),key=i+','+j+low
      if(this.tile!==key){
        const tiles=this.streets.bands(i,j,low)
        this.street.upload(tiles.roads)
        this.yard.upload(tiles.yards)
        this.tile=key
      }
      const line=extent?.join(',')+String(low)+this.rail.selectBridges(distance,bridgeModels)
      if(extent&&this.line!==line){
        this.track.upload(this.rail.bands(extent,low))
        this.line=line
      }
    }
    this.street.show(active&&roads)
    this.yard.show(active)
    this.track.show(active&&!!extent)
  }
  dispose(){
    this.street.dispose();this.yard.dispose();this.track.dispose()
    this.material.dispose()
  }
}
