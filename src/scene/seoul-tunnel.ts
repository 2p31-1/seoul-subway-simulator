import {ExtrudeGeometry,Shape} from 'three'
import {smoothstep} from '../lines.ts'
import type {Course} from '../course.ts'
import {PI,type Batch,type ProfilePoint} from './geometry.ts'
import {drawLoopLeads,loopWidth} from './nine-loop.ts'
import {gapAt,proportions,rails,sidingAt} from './way.ts'
import {slabLine} from './incheon2-track.ts'
import {inTwinBore} from './twin-bore.ts'
import {boreForm,lowFittings,northernKg,wallFittings} from './bores.ts'
import {drawLink,lineNineLinks,openLinks} from './tunnel-links.ts'
import {uiTunnel} from './stations/ui-tunnel.ts'

// The same physical pair is numbered in opposite orders on the return run.
function lineNinePair(c:Course,d:number){
  const previous=c.before(d)
  return Math.min(Number(previous.stop.code),Number(c.stations[previous.index+1]?.stop.code))
}

// Published distances give lengths, not portal coordinates. Centre each
// drive between the station markers, preserving the reversing alignment.
// https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf pp. 7–8
// https://www.newswire.co.kr/newsRead.php?no=108728
type Bore={a:number,z:number,from:number,to:number,partition:boolean}
const designs=new WeakMap<Course,Bore[]>()
export function earlyBores(c:Course){
  let segments=designs.get(c)
  if(segments)return segments
  segments=[]
  if(c.line.code.startsWith('K9')){
    for(const [code,length] of [['903',533],['913',2390/2],['914',1224/2]] as const){
      const i=c.stations.findIndex(st=>st.stop.code===code)
      if(i<0)continue
      const left=c.stations[i],right=c.stations[i+c.dir]
      if(!right)continue
      const [start,end]=left.d<right.d?[left,right]:[right,left]
      const mid=(start.d+end.d)*.5
      segments.push({a:mid-length/2,z:mid+length/2,from:start.d+start.half,
        to:end.d-end.half,partition:code==='903'})
    }
  }
  designs.set(c,segments)
  return segments
}
export function boreAt(c:Course,d:number){
  return earlyBores(c).find(p=>d>=p.a&&d<p.z)
}
export function boreSpacing(c:Course,d:number,base:number){
  const p=earlyBores(c).find(v=>v.from<d&&d<v.to)
  if(!p)return base
  const k=smoothstep(p.from,p.a,d)*(1-smoothstep(p.z,p.to,d))
  // 4.4–4.91 m between centres in the shared vault. Use a wider
  // separation for two independent segment linings under Yeouido.
  return base+((p.partition?4.65:8.64)-base)*k
}

function mouth(){
  const outline=new Shape()
  const q=Math.asin(3.04/3.42)
  outline.moveTo(-4.32,-.45)
  outline.absarc(0,2.59,3.42,PI+q,-q,true)
  outline.lineTo(4.32,-.45)
  outline.lineTo(4.32,6.91)
  outline.lineTo(-4.32,6.91)
  outline.closePath()
  return new ExtrudeGeometry(outline,{depth:.46,curveSegments:24,bevelEnabled:false}).translate(0,0,-.23)
}
let surround:ExtrudeGeometry|undefined
export function borePortal(b:Batch,d:number){
  surround??=mouth()
  for(const x of [0,8.64]){
    b.place(surround,'cement',d,x,0,1,1,1,0x89897f)
    const profile=tunnelProfile('shield',3.42,5.86)
    for(let i=1;i<profile.length;i++){
      const [a,y]=profile[i-1],[z,h]=profile[i]
      b.rod('steel',b.coord(d,x+a,y),b.coord(d,x+z,h),.09,0x777873)
    }
  }
}

// Seokchon and Olympic Park shield construction, Seoul Metropolitan Government.
// https://news.seoul.go.kr/citybuild/archives/215233
// https://news.seoul.go.kr/citybuild/archives/216475
// The interstation limits and finished bore diameter are model estimates.
export function lineNineShield(c:Course,d:number){
  const pair=lineNinePair(c,d)
  return pair>=931&&pair<=935||boreAt(c,d)?.partition===false
}

// Section 910, Fig. 18 gives the lengths of the two drives and of the
// cut-and-cover ventilation shaft. Its station chainage is rounded (17.7 km),
// and cab footage in both directions meets the vault nearer Saetgang, so the
// whole group is set 115 m closer than the chainage alone would put it.
// https://www.apub.kr/ebook/jkta/tunnel_3-4/tunnel_3-4.pdf#page=17
const riverCuts=new WeakMap<Course,number[]>()
export function saetgangCuts(c:Course){
  let cuts=riverCuts.get(c)
  if(cuts)return cuts
  const stop=c.line.code.startsWith('K9')&&c.stations.find(s=>s.stop.code==='916')
  cuts=stop?[299,614.42,645.72,807.096].map(m=>stop.d+c.dir*m).sort((a,b)=>a-b):[]
  riverCuts.set(c,cuts)
  return cuts
}

// Open twin-track vaults between Gimpo Airport and Sports Complex. Metres run
// from the first station towards VHS Medical Center; a negative number is
// taken back from the next station. The runs were timed against both platforms
// in cab footage read every three seconds, so each end may be some 40 m out.
// `wall` marks a vault with a continuous wall between the roads.
// Express footage only shows that Express Bus Terminal to Sinnonhyeon is
// vaulted throughout; the ends of those two are estimates. Next to stations
// with passing roads the box runs on until the last turnout, 250 m out. East of Sinnonhyeon the vault itself is
// wide enough for the third road, see nine-loop.ts.
// https://www.youtube.com/watch?v=E-UYelvslIA
// https://www.youtube.com/watch?v=0FrT1wnaKPY
// https://www.youtube.com/watch?v=WzyIQzoJ_NM
// https://www.youtube.com/watch?v=DvhYSfwWIuI
const vaults:readonly [code:string,from:number,to:number,wall?:true][]=[
  ['902',-330,-100],['903',90,133],['908',90,-150],['909',112,300],
  ['917',603,-84],['918',140,-95],['919',223,-250],['920',250,-93,true],
  ['921',110,333],['922',278,-84],['923',110,-250],['924',250,-110],
  ['925',86,-115],['926',84,-133],['927',84,-250],
  ['928',250,-130],['929',316,-90]
]
export type Vault={a:number,z:number,wall:boolean}
const vaultSpans=new WeakMap<Course,Vault[]>()
export function lineNineVaults(c:Course){
  let list=vaultSpans.get(c)
  if(!list)vaultSpans.set(c,list=!c.line.code.startsWith('K9')?[]:vaults.flatMap(([code,from,to,wall])=>{
    const stop=c.stations.find(s=>s.stop.code===code),next=stop&&c.stations[stop.index+c.dir]
    if(!stop||!next)return []
    const ends=[from,to].map(m=>m<0?next.d+c.dir*m:stop.d+c.dir*m).sort((x,y)=>x-y)
    return [{a:ends[0],z:ends[1],wall:!!wall}]
  }))
  return list
}

// The outer corners above the haunches are closed, with a smooth
// intrados and a level central soffit. Scale only the horizontal axis.
let collar:ExtrudeGeometry|undefined
export function saetgangPortal(b:Batch,d:number,tall=1){
  const extra=loopWidth(b.course,d)/2,centre=gapAt(b.course,d)/2+extra,span=gapAt(b.course,d)/2+Math.abs(extra)+proportions(b.course).side
  if(!collar){
    const face=new Shape()
    face.moveTo(-1,2.54)
    for(let i=1;i<=48;i++){
      const t=PI*i/48
      face.lineTo(-Math.cos(t),Math.min(5.66,2.54+4.05*Math.sin(t)))
    }
    face.lineTo(1,6.68)
    face.lineTo(-1,6.68)
    face.closePath()
    collar=new ExtrudeGeometry(face,{depth:.58,bevelEnabled:false}).translate(0,0,-.29)
  }
  b.place(collar,'cement',d,centre,0,span,tall,1,0x85847e)
}

// Cab footage at 00:55 and 02:45 distinguishes the Yeouido box from the
// twin-track arch beyond Saetgang. Stage 2 beyond Sports Complex uses
// representative section profiles. Pier lengths and spacing are estimates.
// https://www.youtube.com/watch?v=rgWF_vBONXU&t=165s
// https://news.seoul.go.kr/citybuild/archives/204495
export function lineNineArch(c:Course,d:number){
  const [a,b,u,v]=saetgangCuts(c)
  return d>=a&&d<b||d>=u&&d<v||lineNineVaults(c).some(p=>d>=p.a&&d<p.z)||!!boreAt(c,d)?.partition
}
/** The roads of one vault kept apart by a wall up to the crown. */
export function lineNineWall(c:Course,d:number){
  return !!boreAt(c,d)?.partition||lineNineVaults(c).some(p=>p.wall&&d>=p.a&&d<p.z)
}

// Cab footage of Lines 3 and 4 shows the row of piers give way to one wide
// vault on two drives. Metres run from the first station's marker toward the
// second. They are read off the running time, not surveyed.
const drives:Record<string,[string,string,number,number][]>={
  K3:[['348','349',420,1130]],K4:[['417','418',118,1165]]
}
const citySpans=new WeakMap<Course,[number,number][]>()
export function cityVaults(c:Course){
  let list=citySpans.get(c)
  if(list)return list
  list=[]
  for(const [from,to,near,far] of drives[c.line.code]??[]){
    const s=c.stations.find(v=>v.stop.code===from),e=c.stations.find(v=>v.stop.code===to)
    if(!s||!e)continue
    const way=Math.sign(e.d-s.d),p=s.d+way*near,q=s.d+way*far
    list.push([Math.min(p,q),Math.max(p,q)])
  }
  citySpans.set(c,list)
  return list
}
/** Both roads under one vault, on any Korean line. */
export function sharedArch(c:Course,d:number){
  return c.line.code.startsWith('K9')?lineNineArch(c,d):boreForm(c,d)==='arch'||inTwinBore(c,d)||cityVaults(c).some(([a,z])=>d>=a&&d<z)
}
// Sillim Line cab footage shows one horseshoe vault for both roads, with a
// railed walkway between them. Boxes with a row of piers remain at the
// stations and, briefly, partway along three of the runs. Their positions
// come from 5 s frames, so each end may be some 40 m out.
const sillim=new WeakMap<Course,number[]>()
const sillimBoxes=[['S405','S406',.67,80],['S404','S405',.58,60],['S408','S409',.38,60]] as const
export function sillimCuts(c:Course){
  let cuts=sillim.get(c)
  if(cuts)return cuts
  const boxes:[number,number][]=[]
  if(c.line.code==='Kn'){
    for(const st of c.stations){
      const reach=st.half+(st.stop.code==='S405'?110:st.layout==='island'?100:30)
      boxes.push([st.d-reach,st.d+reach])
    }
    for(const [from,to,part,length] of sillimBoxes){
      const a=c.stations.find(s=>s.stop.code===from),b=c.stations.find(s=>s.stop.code===to)
      if(!a||!b)continue
      const d=a.d+(b.d-a.d)*part
      boxes.push([d-length/2,d+length/2])
    }
    boxes.sort((a,b)=>a[0]-b[0])
  }
  cuts=boxes.flat()
  sillim.set(c,cuts)
  return cuts
}
// Pairs of cuts bound the boxes, so an even count before `d` is a vault.
export function sillimArch(c:Course,d:number){
  const cuts=sillimCuts(c)
  return cuts.length>0&&d>cuts[0]&&d<cuts[cuts.length-1]&&cuts.filter(v=>v<=d).length%2===0
}
const vault=(c:Course)=>c.line.code==='Kn'?{base:2,rise:3.5}:{base:2.54,rise:4.05}
let sillimFace:ExtrudeGeometry|undefined
export function sillimPortal(b:Batch,d:number){
  const centre=gapAt(b.course,d)/2,{side,roof}=proportions(b.course),{base,rise}=vault(b.course)
  if(!sillimFace){
    const face=new Shape()
    face.moveTo(-1,base)
    for(let i=1;i<=48;i++){
      const t=PI*i/48
      face.lineTo(-Math.cos(t),Math.min(roof-.12,base+rise*Math.sin(t)))
    }
    face.lineTo(1,5.72)
    face.lineTo(-1,5.72)
    face.closePath()
    sillimFace=new ExtrudeGeometry(face,{depth:.5,bevelEnabled:false}).translate(0,0,-.25)
  }
  b.place(sillimFace,'cement',d,centre,0,centre+side,1,1,0x9a978e)
}
// The walkway lies clear of both guide rails. Heights and the 2.5 m post
// spacing are estimated against the car floor in the footage.
function sillimWalk(b:Batch,a:number,z:number,centre:(d:number)=>number){
  b.sweep('cement',a,z,[[-.4,-.38,.6],[-.4,.36],[.4,.36],[.4,-.38,.6]],0xa3a097,2,2,centre)
  for(const x of [-.34,.34]){
    for(const y of [.88,1.38])b.sweep('steel',a,z,[[x-.022,y-.02],[x,y+.02],[x+.022,y-.02]],0x9c9d99,1,4,centre)
    repeat(a,z,2.5,d=>b.box('steel',d,centre(d)+x,.87,.045,1.02,.045,0x9c9d99))
  }
}

type TunnelShape='box'|'arch'|'shield'
function repeat(a:number,z:number,pitch:number,draw:(d:number,i:number)=>void,offset=0){
  for(let i=Math.ceil((a-offset)/pitch);i*pitch+offset<z-1e-5;i++)draw(i*pitch+offset,i)
}

export function tunnelProfile(shape:TunnelShape,wall:number,roof:number,cy=2.59,base=2.54,rise=4.05,facets=24):ProfilePoint[]{
  if(shape==='box')return [
    [-wall,-.4,.49],[-wall,1],[-wall,roof-.55],[-wall+.41,roof,.76],
    [wall-.41,roof,.76],[wall,roof-.55],[wall,1],[wall,-.4,.49]]
  const profile:ProfilePoint[]=[]
  if(shape==='arch'){
    profile.push([-wall,-.4,.49])
    for(let i=0;i<=facets;i++){
      const t=PI*i/facets
      profile.push([-wall*Math.cos(t),base+rise*Math.sin(t),.92+.08*Math.cos(t*4)])
    }
    profile.push([wall,-.4,.49])
  }else{
    for(let i=0;i<=24;i++){
      const t=PI*(1.33-1.66*i/24)
      profile.push([wall*Math.cos(t),cy+wall*Math.sin(t)])
    }
  }
  return profile
}

export function seoulTunnel(b:Batch,a:number,z:number,tube:boolean){
  if(b.course.line.code==='Kl')return uiTunnel(b,a,z,tube)
  const c=b.course,nine=c.line.code.startsWith('K9')
  const singleBox=tube&&c.nearest((a+z)/2).layout==='stacked'
  const shape:TunnelShape=singleBox?'box':tube?'shield':sharedArch(c,(a+z)/2)||sillimArch(c,(a+z)/2)?'arch':'box'
  const dim=proportions(c),roof=dim.roof,wall=shape==='shield'?(nine?3.42:dim.tubeR):dim.side
  const cy=nine?2.59:dim.cy
  // The third road at Sinnonhyeon widens the bore on its own side only.
  const middle=(d:number)=>tube?0:gapAt(c,d)*.5,wider=(d:number)=>tube?0:loopWidth(c,d)/2
  const centre=(d:number)=>middle(d)+wider(d)
  const half=(d:number)=>wall+middle(d)+Math.abs(wider(d))-(tube?0:Math.min(0,sidingAt(c,d)))
  const width=(d:number)=>half(d)/wall
  const low=lowFittings(c,(a+z)/2),divided=boreForm(c,(a+z)/2)==='divided'
  const pitch=nine?12:low?.pitch??15
  const illumination=(d:number,_x:number,y:number)=>{
    const pool=.5+.5*Math.cos(2*PI*(d-1.25)/pitch)
    return (.53+.63*pool*pool)*(.65+.35*Math.min(1,Math.max(0,y)/1.5))
  }
  const {base,rise}=vault(c)
  const profile=tunnelProfile(shape,wall,roof,cy,base,rise,c.line.code==='Kn'?12:24)
  b.sweep(shape==='shield'?'liner':'cement',a,z,profile,nine?0xc1beb4:slabLine(c)?0xc8c4ba:northernKg(c,(a+z)/2)?0xcac7c6:0xaaa7a0,4.8,low?2:1.5,centre,illumination,false,width)
  b.sweep('bed',a,z,[[-wall,-.38],[wall,-.38]],0x454648,3,1.5,centre,undefined,false,width)
  if(nine)for(const l of lineNineLinks(c))if(l.high>a&&l.low<z)drawLink(b,a,z,l)
  if(nine)drawLoopLeads(b,a,z,rails)
  if(nine&&lineNineWall(c,(a+z)/2)){
    // A single NATM vault, divided all the way up to the crown.
    b.sweep('cement',a,z,[[-.105,-.39],[-.105,6.59],[.105,6.59],[.105,-.39]],0x948e82,3.2,1.5,centre,illumination)
    b.sweep('cement',a,z,[[-.19,-.38],[-.19,.19],[.19,.19],[.19,-.38]],0x6b6860,2,1.5,centre)
    repeat(a,z,6,d=>b.box('base',d,centre(d),3.09,.219,6.92,.018,0x484541))
  }else if(nine&&boreAt(c,(a+z)/2)){
    // The second road remains visible through the neighbouring mouth.
    b.sweep('liner',a,z,profile,0x888782,4.8,1.5,()=>8.64,illumination)
    b.sweep('bed',a,z,[[-wall,-.38],[wall,-.38]],0x454648,3,1.5,()=>8.64)
  }
  if(divided){
    b.sweep('cement',a,z,[[-.2,-.39],[-.2,roof],[.2,roof],[.2,-.39]],0x9b978e,3.2,1.5,centre,illumination)
    repeat(a,z,12,d=>b.box('base',d,centre(d),roof/2-.2,.412,roof+.38,.018,0x5c5851))
  }else if(shape==='box'){
    // Separate the shuttle approaches where they straddle Gwangmyeong's
    // high-speed platforms. Follow the moving outer road on the far side.
    const along=(a+z)/2
    if(nine){
      const [,start,end]=saetgangCuts(c)
      if(along>=start&&along<end){
        // Recessed ventilation louvres along both sides of the shaft.
        for(const side of [-1,1])for(const delta of [-5,0,5]){
          const d=(start+end)/2+delta
          if(d<a||d>=z)continue
          const x=centre(d)+side*(half(d)-.085)
          b.box('rubber',d,x,4.13,.1,1.58,4.72,0x242625)
          for(let i=0;i<10;i++)
            b.box('steel',d,x-side*.09,3.45+.15*i,.13,.054,4.63,0x72756e)
          for(const q of [-2.33,0,2.33])
            b.box('steel',d+q,x-side*.12,4.13,.15,1.62,.075,0x868880)
        }
      }
    }
    const shuttle=c.line.code==='K1G'&&c.nearest(along).stop.code==='P144-1'&&gapAt(c,along)>6
    if(shuttle){
      b.sweep('cement',a,z,[[2.55,roof],[2.26,roof-.49],[2.26,-.39]],0x928a85,3,1.5,undefined,illumination)
      b.sweep('cement',a,z,[[-2.26,-.39],[-2.26,roof-.49],[-2.55,roof]],0x948884,3,1.5,d=>gapAt(c,d),illumination)
    }
    // Long plain reinforced-concrete piers. No hazard bands on the shaft.
    repeat(a,z,nine?8:9,(d,i)=>{
      const x=centre(d),span=half(d),length=nine?2.32:1.84
      // Between the running roads, and beside the third one where there is room.
      const wide=loopWidth(c,d),main=middle(d)+Math.sign(wide)*middle(d)
      const piers=!shuttle&&middle(d)>1.83&&!sidingAt(c,d)?[middle(d),...(Math.abs(wide)>5?[main+wide/2]:[])]:[]
      for(const x of piers){
        if(x===middle(d)&&(nine?lineNineLinks(c):openLinks(c)).some(l=>d>l.low-3&&d<l.high+3))continue
        b.box('column',d,x,roof*.5-.21,.36,roof+.31,length,i%3?0x94938c:0x898984)
        b.box('cement',d,x,roof-.54,.58,.87,length+.24,0x86847e)
        b.box('cement',d,x,.04,.43,.61,length+.09,0x646460)
      }
      if(nine){
        b.box('cement',d,x,roof-.23,span*2-.18,.48,.55,0x96948e)
        for(const sign of [-1,1]){
          b.box('cement',d,x+sign*(span-.11),roof*.5,.24,roof,.52,0xa3a096)
          b.box('cement',d,x+sign*(span-.47),roof-.67,.94,.32,.54,0x96948e,0,0,-sign*.75)
        }
      }
    })
  }else{
    // Shallow lining joints and alternating segment seams in the shield.
    // The surveyed bores are cast in long plain bays, without segments.
    const stride=low?2:1
    repeat(a,z,low?12:tube?1.5:10,(d,i)=>{
      const span=width(d),mid=centre(d)
      if(tube&&!low){
        // Flat seams a centimetre off the lining. There are so many that
        // round ones would weigh more than the rest of the station.
        const near=([x,y]:ProfilePoint):ProfilePoint=>{
          const X=mid+x*span,dx=X-mid,dy=y-cy,k=1-.01/Math.hypot(dx,dy)
          return [mid+dx*k,cy+dy*k]
        }
        b.sweep('rubber',d-.013,d+.013,profile.map(near),0x504f4b)
        const end=d+1.5
        // The two bores swap sides at Namtaeryeong. A seam ends there.
        if(end<=z&&b.course.layoutSign(d)===b.course.layoutSign(end))for(let j=1;j<profile.length;j++)if((j+i%2*2)%4===0){
          const p=near(profile[j-1]),q=near(profile[j]),t=.024/Math.hypot(q[0]-p[0],q[1]-p[1])
          b.sweep('rubber',d,end,[p,[p[0]+(q[0]-p[0])*t,p[1]+(q[1]-p[1])*t]],0x565650)
        }
        return
      }
      for(let j=stride;j<profile.length;j+=stride){
        const [x,y]=profile[j-stride],[u,v]=profile[j]
        b.rod('rubber',b.coord(d,mid+x*span,y),b.coord(d,mid+u*span,v),tube?.013:.017,0x504f4b)
      }
    })
    // The existing trolley-wire hangers end at the standard box roof.
    // Rubber-tyred Sillim trains collect current beside the track instead.
    if(!slabLine(c)&&c.line.code!=='Kn')repeat(a,z,7.5,d=>{
      const span=half(d),x=centre(d)
      for(const rail of tube?[0]:[0,2*middle(d)]){
        const crown=tube?cy+wall:base+rise*Math.sqrt(1-((x-rail)/span)**2)
        if(crown<=roof-.2)continue
        b.box('steel',d,rail,(roof-.18+crown)/2,.072,crown-roof+.2,.07,0x646464)
      }
    },.23)
  }
  if(shape==='arch'&&c.line.code==='Kn'){
    sillimWalk(b,a,z,centre)
    // A radiating cable clipped to each haunch, well above the lamps.
    for(const sign of [-1,1])b.sweep('rubber',a,z,[[-.04,3.42],[0,3.36],[.04,3.42]],0x2b2b2b,1,4,d=>centre(d)+sign*(half(d)*.917-.06))
  }
  for(const sign of [-1,1]){
    const edge=(d:number)=>centre(d)+sign*(half(d)-(shape==='shield'?.48:0))
    const depth=sign*(tube?.59:.71)
    b.sweep('cement',a,z,[[0,.21],[-depth,.21],[-depth,-.4]],0x83827d,3,2,edge,illumination)
    if(low){
      // A ring closes in above the walkway; the box and the vault stand upright.
      wallFittings(b,a,z,sign,edge,shape==='shield'?-.36:0,low)
      continue
    }
    // The power and signalling cable racks stay below the inspection lamps.
    for(let i=0;i<(nine?5:7);i++){
      const y=.48+i*.132+(i>=4?.25:0),x=-sign*(i<4?.17:.12),r=i<4?.044:.034
      b.sweep(i<4?'rubber':'steel',a,z,[[x-r,y],[x-r*.64,y+r],[x+r*.64,y+r],[x+r,y],[x+r*.62,y-r],[x-r*.62,y-r],[x-r,y]],
        i<4?0x2d2d2e:0x565656,1,3,edge)
    }
    repeat(a,z,3,(d,i)=>{
      const x=edge(d)
      b.box('steel',d,x-sign*.05,.95,.061,1.41,.053,0x61615f)
      for(const y of [.405,1.18])b.box('steel',d,x-sign*.15,y,.31,.044,.058,0x727370)
      if(i%16===4&&sign<0){
        b.box('steel',d,x-sign*.23,1.04,.34,1.58,.77,0x858784)
        b.box('base',d,x-sign*.41,1.17,.023,.13,.28,0x433c38)
      }
    })
    if(nine&&shape==='box'&&sign>0)continue
    repeat(a,z,pitch,d=>{
      const x=edge(d)-sign*(shape==='box'?.28:tube?.12:.19)
      const y=nine?3.04:tube?cy+.67:2.84
      b.box('steel',d,x,y,.124,.19,1.48,0x555659)
      b.box('lamp',d,x-sign*.078,y,.055,.092,1.36,nine?0xf5f4e2:0xc8e2f5)
      b.box('base',d,x-sign*.09,y,.07,.12,.026,0x717474)
    },1.25)
  }
  return true
}
