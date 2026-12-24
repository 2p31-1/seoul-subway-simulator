import {platformDetails} from './platform-details.ts'
import type {Course,Platform} from '../course.ts'
import {stationSurvey} from './station-survey.ts'
import {smoothstep} from '../lines.ts'
import {HALF,PI,tint,type Batch} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {ballast} from './ballast.ts'
import {railCentre} from './turnout.ts'
import {suspension,supports} from './catenary.ts'
import {barrier as wall} from './verge.ts'
import type {NoiseRun} from '../seoul/noise.ts'
import type {signs} from './signs.ts'
import type {Apron} from './openStation.ts'

// Distances from the platforms; +1 is the Sindorim side.
const outerEdge:[number,number,1|-1,NoiseRun['style']][]=[
  [153,357,1,'ivyBank'],[367,475,1,'copedWall'],[153,210,-1,'lowFence'],[337,475,-1,'fenceRail']
]
// OSM 624851875–82, 315166253/5 and 1418621446–59. The transverse
// origin is midway between the local lines. Positive faces the plaza.
// Resolve the section relative to the selected road for each timetable.
const roads=[2.15,-2.15,-15,-19.3,-30.8,-35.3,-47,-52.1,-64.1]
const north=[2.15,-2.15,-8.1,-12.4,-17.2,-21.8,-26.6,-31.3,-36.4]
const south=[2.15,-2.15,-7.5,-11.8,-19,-24,-35,-40.2,-49.7]
// The mapped yard takes over 465 and 475 m out. Meet its tracks there. On
// the Singil side the platform roads have run together by then.
const northSeam=[2.15,-2.15,-6.15,-10.35,-14.55,-18.95,-20.35,-22.85,-22.85]
const southSeam=[2.15,-2.15,-6.75,-11.45,-17.25,-23.85,-35.55,-41.15,-49.25]

export function yeongdeungpoLayout(c:Course,st:Platform,d:number){
  const t=(d-st.d)*c.dir
  const active=Number(st.platform)-1
  const approach=smoothstep(139,415,Math.abs(t))
  const points=t<0?north:south
  const position=(i:number)=>{
    // On the Sindorim side the two low islands continue well beyond
    // the end of all three high platforms.
    const k=t>0&&i>=5?smoothstep(139,460,t):approach
    const x=roads[i]+k*(points[i]-roads[i])
    return x+smoothstep(382,462,Math.abs(t))*((t<0?northSeam:southSeam)[i]-x)
  }
  const origin=position(active)
  return roads.map((_,i)=>(position(i)-origin)*c.dir)
}

export function yeongdeungpoAxis(c:Course,st:Platform,d:number,down:boolean){
  // A Seoul express may already use the down main through platform 8.
  const road=st.platform==='8'?(down?8:5):(down?7:6)
  return yeongdeungpoLayout(c,st,d)[road]
}

// Replacement for the separately elevated OSM scenery tracks at the station.
export function yeongdeungpoMapped(x:number,z:number){
  const u=x+6249.294,v=z-5577.896
  const t=-.89299*u+.45008*v,q=-.45008*u-.89299*v-2.15
  return t>-465&&t<475&&q<17&&q>Math.min(0,(t+225)*.32)-83
}

export function yeongdeungpoYard(b:Batch,st:Platform,a:number,z:number){
  const c=b.course,active=Number(st.platform)-1
  const paired=active<4
  const section=(d:number)=>yeongdeungpoLayout(c,st,d)
  const center=(d:number)=>section(d)[0]
  const left=(d:number)=>center(d)+c.dir*11.8
  const right=(d:number)=>section(d)[8]-c.dir*5
  const shift=(d:number)=>(left(d)+right(d))*.5
  const width=(d:number)=>Math.abs(left(d)-right(d))/76
  const shade=(d:number)=>.43+.57*smoothstep(85,147,Math.abs(d-st.d+32*c.dir))
  const stone=ballast(b.kit)
  b.sweep(stone,a,z,[[-38,-.71],[-37,-.47],[37,-.47],[38,-.71]],0xafa797,1.6,3,shift,shade,false,width)
  // Boards beside the platforms only. Beyond them the outer edge is a hedge
  // and a coped wall towards Sindorim, and a net and a low fence towards Singil
  // (docs/noise-walls/cab-survey.md).
  const edge=(d:number)=>center(d)+c.dir*(4.3+7.2*(1-smoothstep(145,230,Math.abs(d-st.d))))
  for(const [near,far,way,style] of outerEdge){
    const s=way*c.dir,first=st.d+Math.min(s*near,s*far),last=st.d+Math.max(s*near,s*far)
    const from=Math.max(a,first),to=Math.min(z,last),side=c.dir
    if(from<to)wall(b,{first,last,side,style,a:from,z:to},side,edge,{x:edge,lift:()=>0,deep:.7})
  }
  const lo=Math.max(a,st.d-145),hi=Math.min(z,st.d+145)
  if(lo<hi){
    const barrier=edge
    b.sweep('cement',lo,hi,[[-.11,-.68],[-.11,.71],[.11,.71],[.11,-.68]],0x999589,1.3,2,barrier)
    for(let i=0;i<4;i++){
      const y=.71+i*.5
      b.sweep('base',lo,hi,[[-.068,y],[-.068,y+.484],[.068,y+.484],[.068,y]],0x77817d,1,2,barrier)
    }
    for(let d=Math.ceil(lo/3)*3;d<hi;d+=3)b.box('steel',d,barrier(d),1.72,.2,2.08,.112,0x777a73)
  }
  const g=railCentre(1.435)
  for(let i=0;i<roads.length;i++){
    if(i===active||paired&&i===(active^1))continue
    const axis=(d:number)=>section(d)[i]
    b.sweep(stone,a,z,[[-1.91,-.48],[-1.32,-.262],[1.32,-.262],[1.91,-.48]],0xb6ada1,1.7,2,axis,shade)
    for(let d=Math.ceil(a/.65)*.65;d<z;d+=.65)
      b.box('sleeper',d,axis(d),-.212,2.47,.124,.248,shade(d)<.7?0x69655f:0x958e85)
    for(const q of [-g,g]){
      b.sweep('grime',a,z,[[q-.065,-.15],[q-.013,-.112],[q-.013,-.021],[q+.013,-.021],[q+.013,-.112],[q+.065,-.15]],0x734d39,1,2,axis)
      b.sweep('chrome',a,z,[[q-.0335,-.028],[q-.032,0],[q+.032,0],[q+.0335,-.028]],0xc9c9bd,1,2,axis,shade)
    }
    for(const h of [5.2,5.96])
      b.sweep('steel',a,z,[[-.014,h-.014],[-.014,h+.014],[.014,h+.014],[.014,h-.014]],0x47433d,1,3,axis)
  }
  supports(a,z,d=>{
    const t=(d-st.d)*c.dir,axes=section(d)
    const covered=t>=-141&&t<75
    if(!covered){
      const lo=Math.min(left(d),right(d)),hi=Math.max(left(d),right(d))
      const span=hi-lo
      for(const q of [lo,hi]){
        b.box('cement',d,q,3.25,.4,7.8,.42,0x999790)
        b.box('cement',d,q,.37,.86,1.89,.91,0x848178)
      }
      for(const y of [6.63,7.26])b.box('steel',d,shift(d),y,span,.095,.097,0x706e65)
      const count=Math.ceil(span/1.45)
      for(let j=0;j<count;j++){
        const h=j%2?.315:-.315
        b.rod('steel',b.coord(d,lo+span*j/count,6.945+h),
          b.coord(d,lo+span*(j+1)/count,6.945-h),.042,0x686861,.076)
      }
    }
    for(const [i,x] of axes.entries()){
      if(i===active||paired&&i===(active^1))suspension(b,d,x,i%2?1:-1,6.63)
      else{
        b.box('steel',d,x,6.29,.056,.66,.058,0x747674)
        b.box('steel',d,x+.73,5.92,.04,1.4,.04,0x747674)
        b.box('steel',d,x+.36,5.2,.78,.043,.043,0x747674)
      }
    }
  })
}

// Tubular space frame under brown corrugated sheets, with a roof light along
// the ridge (#480, #24534, #25956, #29864). Sizes are read from the photographs.
const eaves=73,chord=4.86,mint=0x5fae9c
function trussRoof(b:Batch,at:(t:number)=>number,u:number,v:number,mid:(d:number)=>number,half:(d:number)=>number,deck:number){
  const a=Math.min(at(u),at(v)),z=Math.max(at(u),at(v)),top=(q:number)=>6-.55*Math.abs(q)
  for(const o of [-1,1]){
    b.sweep('roof-deck',a,z,[[o*.14,top(.14)],[o,top(1)]],deck,.8,3,mid,undefined,false,half)
    b.sweep('base',a,z,[[o*.14,top(.14)+.08],[o,top(1)+.08],[o,top(1)-.13]],0x7f8587,1,3,mid,undefined,false,half)
  }
  b.sweep('glass',a,z,[[-.15,top(.14)+.12],[0,top(0)+.2],[.15,top(.14)+.12]],0xf1ead6,1,3,mid,undefined,false,half)
  const bays=4,n=Math.round((v-u)/2.7),pitch=(v-u)/n
  const node=(i:number,j:number)=>{const d=at(u+i*pitch);return b.coord(d,mid(d)+half(d)*.88*(2*j/bays-1),chord)}
  const apex=(i:number,j:number)=>{const d=at(u+(i+.5)*pitch),q=.88*(2*(j+.5)/bays-1);return b.coord(d,mid(d)+half(d)*q,top(q)-.07)}
  for(let i=0;i<=n;i++)for(let j=0;j<=bays;j++){
    if(j<bays)b.rod('paint',node(i,j),node(i,j+1),.032,mint,.064)
    if(i===n)continue
    b.rod('paint',node(i,j),node(i+1,j),.036,mint,.072)
    if(j===bays)continue
    if(i<n-1)b.rod('paint',apex(i,j),apex(i+1,j),.03,mint,.06)
    for(const [k,l] of [[i,j],[i+1,j],[i,j+1],[i+1,j+1]])b.rod('paint',node(k,l),apex(i,j),.026,mint,.052)
  }
  for(const o of [-1,1])b.sweep('strip',a,z,[[-.06,chord-.16],[.06,chord-.16]],0xe0e7df,1,3,d=>mid(d)+o*(half(d)-.9))
}

type Labels=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void

// The intercity islands do not carry the Line 1 station number or
// directions to Singil and Sindorim. The shuttle also has its own board.
function nameboard(b:Batch,number=0){
  const key='yeongdeungpo-name-'+number
  if(typeof document==='undefined')return key
  if(!b.kit.has(key)){
    const destination=['','서울역 · 연천','인천 · 신창','용산 급행','동인천 급행','광명 셔틀 · 서울역',
      '용산 · 서울','용산 · 서울','부산 · 목포','부산 · 목포']
    b.kit.sign(key,canvasMap(672,144,(g,w,h)=>{
      g.fillStyle='#164376';g.fillRect(0,0,w,h)
      g.fillStyle='#fff';g.textAlign='center'
      if(!number){
        g.font='bold 89px sans-serif';g.fillText('영등포역',173,103)
        g.font='45px sans-serif';g.fillText('Yeongdeungpo',499,90,304)
        return
      }
      g.font='bold 84px sans-serif';g.fillText('영등포',180,83)
      g.font='38px sans-serif';g.fillText('Yeongdeungpo',180,127)
      g.fillStyle='#ffdb52';g.font='bold 72px sans-serif';g.fillText(String(number),490,73)
      g.fillStyle='#fff';g.font='bold 38px sans-serif';g.fillText(destination[number],490,122,305)
    }))
  }
  b.ownSign(key)
  return key
}

// 1 is a side platform. 2/3 and 4/5 are shared high islands, 6/7 and 8/9
// are lower and displaced towards Sindorim. Their railheads share y = 0.
// Front camera vVKWyFbRGKY 56:08–57:12, rear 11Lu96qJOYE 9:37–9:52.
export function yeongdeungpoStation(b:Batch,st:Platform,_aprons:Apron[],labels:Labels,f:number,_gap:number,bench:Bench){
  const detail=platformDetails(b.course.line.code,st.stop.code,0)
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const c=b.course,dir=c.dir,at=(t:number)=>st.d+dir*t
  // The 2/3 island belongs to the same hall when driving the shuttle.
  // Its observed round piers are not on the shuttle's own platform 5.
  const local=platformDetails(c.line.code==='K1G'?'K1':c.line.code,st.stop.code,1)
  const active=Number(st.platform)-1
  const section=(d:number)=>yeongdeungpoLayout(c,st,d)
  const center=section(st.d)
  const edge=st.edge
  for(const first of [0,1,3,5,7]){
    const last=first===0?0:first+1
    const high=first<5,h=high?f:.5
    const a=at(high?-136:-76),z=at(high?138:first===5?385:370)
    const lo=Math.min(a,z),hi=Math.max(a,z)
    const mid=(d:number)=>{
      const xs=section(d)
      return first===0?xs[0]+dir*(edge+4.15):(xs[first]+xs[last])/2
    }
    const half=(d:number)=>{
      const xs=section(d)
      return first===0?4.15:Math.abs(xs[first]-xs[last])/2-(high?edge:1.73)
    }
    const span=half(st.d)*2,x=mid(st.d)
    b.sweep('cement',lo,hi,[[-1,-.48],[-1,h-.13],[1,h-.13],[1,-.48]],0x918d84,.48,3,mid,undefined,false,half)
    b.sweep('paving-open',lo,hi,[[-4.2,h-.14],[-4.2,h],[4.2,h],[4.2,h-.14]],high?survey.floor??0xbbb9ae:0x918e82,2.1,3,mid,
      // The tubes under the building light the floor (#28378, #19201).
      high?d=>dir*(d-st.d)<eaves?2.2:1:undefined,false,d=>half(d)/4.2)
    for(const end of [a,z])b.box('cement',end,mid(end),(h-.47)/2,half(end)*2,h+.47,.14,0x88847e)
    for(const end of [a,z]){
      const w=half(end)*2-.6
      for(const y of [.41,.72,1.05])b.box('steel',end,mid(end),h+y,w,.044,.046,0x777772)
      for(let j=0;j<=6;j++)b.box('steel',end,mid(end)+w*(j/6-.5),h+.53,.055,1.06,.058,0x777772)
    }
    for(const i of first===0?[0]:[first,last]){
      const sign=i%2?1:-1
      const side=sign*dir
      const face=(d:number)=>section(d)[i]-side*(high?edge:1.73)
      const stripe=(d:number)=>face(d)-side*(high?.68:.57)
      b.sweep('bumps',lo,hi,[[-.15,h+.012],[.15,h+.012]],0xf5ca53,.3,2,stripe)
      b.sweep('base',lo,hi,[[-.06,h+.01],[.06,h+.01]],0xe4dfc9,1,2,d=>face(d)-side*.085)
      if(!high||i===active)continue
      // The screens follow the curve at the ends of the platform.
      const glass=(d:number)=>face(d)-side*.17
      const from=st.d-105,to=st.d+105
      // Pale under the tubes as well (#28378).
      const lit=(d:number)=>dir*(d-st.d)<eaves?2.4:1.1
      b.sweep('glass',from,to,[[-.018,h],[-.018,h+2.2],[.018,h+2.2],[.018,h]],0x77948e,1,3,glass)
      b.sweep('steel',from,to,[[-.12,h+2.2],[-.12,h+2.94],[.12,h+2.94],[.12,h+2.2],[-.12,h+2.2]],0xc3c7c8,1,3,glass,lit)
      b.sweep('base',from,to,[[-.05,h+.02],[-.05,h+.42],[.05,h+.42],[.05,h+.02]],0xbfc3c4,1,3,glass,lit)
      b.sweep('paint',from,to,[[side*.139,h+2.2865],[side*.139,h+2.3335]],0x29507a,1,3,glass)
      for(const d of [from,to])b.box('steel',d,glass(d),h+2.57,.23,.73,.04,0xb2b3ac)
      for(let t=-104;t<=104;t+=2){
        const d=at(t)
        b.box('steel',d,glass(d),h+1.12,.1,2.24,.079,tint(0xb9bcbd,lit(d)))
        if(t%20===0)b.face(nameboard(b,i+1),d,glass(d)+side*.127,h+2.64,3.12,.57,side*HALF)
      }
    }
    // The intercity canopies continue into daylight west of the hall.
    const start=high?-135:-70,end=high?134:354
    const roof=high?4.95:5.05,lining=5.7
    const soffit=0xc2c7b7
    // The station building covers the platforms up to here. Beyond it they
    // have roofs of their own on tubular trusses.
    const l=Math.min(at(start),at(eaves)),r=Math.max(at(start),at(eaves))
    trussRoof(b,at,eaves,end,mid,half,detail.ceiling??0xa38d78)
    const opening=[at(-30),at(-2)]
    // A corrugated lining hangs over the middle, with the dark slab on both
    // sides of it (#28378, #19201).
    if(high)for(const [a,z] of [[l,Math.min(...opening)],[Math.max(...opening),r]]){
      b.sweep('roof-deck',a,z,[[.62,lining],[-.62,lining]],0x8e8a86,.8,3,mid,undefined,false,half)
      for(const s of [-1,1])b.sweep('paint',a,z,[[s*.62-.01,lining+.3],[s*.62-.01,lining-.04],[s*.62+.01,lining-.04],[s*.62+.01,lining+.3]],0x5c5a57,1,3,mid,undefined,false,half)
    }else for(const [a,z] of [[l,Math.min(...opening)],[Math.max(...opening),r]]){
      b.sweep('paint',a,z,[[-1,roof],[-1,roof+.25],[1,roof+.25],[1,roof]],soffit,.62,3,mid,undefined,false,half)
      b.sweep('paint',a,z,[[1,roof],[-1,roof]],soffit,.62,3,mid,undefined,false,half)
    }
    if(!high)for(const side of [-1,1]){
      const band=span/2-1.38
      b.box('paint',at(-16),x+side*(1.38+band/2),roof+.125,band,.25,28,0x6e706a)
    }
    for(const side of [-1,1]){
      const rim=(d:number)=>mid(d)+side*(half(d)-.84)
      b.sweep('strip',l,r,[[-.06,roof-.059],[.06,roof-.059]],0xe0e7df,1,3,rim)
      if(!high)b.sweep('base',l,r,[[-.1,roof-.17],[-.1,roof+.16],[.1,roof+.16],[.1,roof-.17]],0x5f676a,1,3,d=>mid(d)+side*(half(d)-.14))
      for(const [q,y] of [[l,roof],[r,roof]] as const)if(high&&q<r)for(let d=q+2;d<r;d+=8)b.box('steel',d,rim(d),(y+6.57)/2,.035,6.57-y,.035,0x5f6164)
    }
    for(let t=start+4;t<end;t+=9){
      const d=at(t),q=mid(d),under=t<eaves
      const top=under?6.92:chord
      const stairs=t>-31&&t<2
      if(stairs)continue
      if(under){
        // Under the building: cream above a red band, green below.
        b.box('cement',d,q,(top+h)/2,.73,top-h,.78,0xc9c4b9)
        b.box('paint',d,q,h+.82,.75,1.64,.8,high?0x4c9a7c:0x388b79)
        b.box('paint',d,q,h+.09,.77,.18,.82,0x26252a)
        b.box('paint',d,q,h+1.78,.75,.28,.8,high?0xa8503c:0x9d4a4b)
      }else{
        const plinth=local.baseHeight??.16
        b.pole('paint',d,q,(top+h)/2,.25,top-h,first===1?local.postColor??mint:mint)
        b.pole('base',d,q,h+plinth/2,.262,plinth,local.base??0x26252a)
        b.pole('paint',d,q,h+1.72,.256,.34,local.band??0xb14f34)
        for(const s of [-1,1])b.rod('paint',b.coord(d,q,top-.7),b.coord(d,q+s*1.5,chord),.05,mint,.1)
      }
      const girder=first===1?local.beam??survey.beam:survey.beam
      if(under)b.box('steel',d,q,high?lining+.18:roof-.16,half(d)*1.93,.25,.21,high?girder??0x767974:0x767974)
      if(t<end-10&&Math.abs(t-start-4)%36===0){
        for(const s of [-1,1]){
          b.box('base',d,q+s*.42,h+2.07,.1,.78,3.44,0x172733)
          b.face(nameboard(b,1+(s===dir?first:last)),d,q+s*.478,h+2.07,3.3,.69,s*HALF)
        }
        if(first===1&&local.bench!==undefined){
          const seat=at(t+4),u=mid(seat)
          for(const k of [-1,0,1])b.box('paint',seat,u+k*.154,h+.444,.146,.064,2.42,local.bench)
          for(const k of [-.89,.89])b.box('steel',seat+k,u,h+.21,.34,.42,.105,0x646660)
        }else if(high)bench(at(t+4),q,dir)
      }
    }
    // Stairs to the concourse above the platform.
    const w=Math.min(span-2.8,2.48)
    for(let j=0;j<39;j++){
      const y=h+(7.38-h)*(j+1)/39
      b.box('base',at(-30+j*.31),x,(h+y)/2,w,y-h,.315,0x969991)
      b.box('steel',at(-30.147+j*.31),x,y,w,.022,.043,0xd9d8c8)
    }
    for(const s of [-1,1]){
      const rail=x+w*s/2
      b.rod('steel',b.coord(at(-30),rail,h+1.05),b.coord(at(-18),rail,8.38),.045,0xcfcebd)
      b.box('tile',at(-10),rail,(7.05+h)/2,.16,7.05-h,16.5,0xbdbbb0)
    }
    b.box('base',at(-31),x,h+2.58,2.64,.59,.12,0x282f33)
    b.face(labels.exit,at(-31.08),x,h+2.58,2.54,.53,dir>0?0:PI)
  }
  // The two overpass piers land in the gaps between the running
  // lines. Place them on the intercity island and beyond platform 2/3.
  const offset=stationOffset(c,st)
  for(const [t,i] of [[105,5],[178,1]]){
    const d=at(t-offset),xs=section(d),q=(xs[i]+xs[i+1])/2
    b.box('cement',d,q,3.62,1.57,8.6,2.22,0x93928c)
    b.box('cement',d,q,7.99,4.8,.78,3.1,0x868581)
  }
  stationBuilding(b,st,center)
}

function stationOffset(c:Course,st:Platform){
  return c.line.code==='K1G'?16.4:st.platform==='8'||st.platform==='5'?2.4:0
}

// OSM 624851882 records the stepped station footprint. The concourse,
// shop storeys and rooftop plant are visual estimates from the aerial view.
function stationBuilding(b:Batch,st:Platform,tracks:number[]){
  const dir=b.course.dir
  const offset=stationOffset(b.course,st)
  const at=(t:number)=>st.d+dir*(t-offset)
  const x=(q:number)=>tracks[0]+dir*(q-roads[0])
  const box=(key:string,t:number,q:number,y:number,w:number,h:number,l:number,color:number)=>
    b.box(key,at(t),x(q),y,w,h,l,color)
  box('cement',-35,-16.5,7.5,70,1.18,210,0x595750)
  // The road deck cuts diagonally across the corner of the plan. Step
  // the rear wing back along it, rather than enclosing the overpass.
  const rear=[52,40,31,26,18,9]
  for(const [i,end] of rear.entries()){
    const q=-55-i*8,t=(end-90)/2
    box('cement',t,q,7.5,8,1.18,end+90,0x595750)
    box('tile',t,q,13.6,8,11,end+90,0xaaa9a1)
  }
  box('cement',-2,26,7.5,20,1.18,156,0x77786e)
  for(let t=-136;t<=70;t+=6){
    const back=t>=-88?-49-8*rear.filter(end=>t<end).length:-49
    box('base',t,(back+16)/2,6.75,16-back,.39,.45,0x474641)
    if(t>=-88&&t<24)box('cement',t,-84,3.25,1.28,7,1.2,0x959890)
  }
  for(const q of [13.1,-8.4,-25.2,-41,-58]){
    const start=q<-50?-89:-140
    const end=q<-50?48:70
    box('base',(start+end)/2,q,6.57,.94,.74,end-start,0x4d4944)
  }
  box('tile',-35,13.25,3.29,.55,7.48,210,0xa9aca6)
  box('cement',-40.5,-95.5,3.25,3.3,7.5,99,0xa09f93)
  box('tile',-35,-16,13.6,68,11,210,0xd3cfc6)
  box('tile',-1,25,13.6,22,11,156,0xc7c5bb)
  box('cement',-17,33,3.72,37,8.46,122,0x999990)
  // Horizontal glazing and pale stonework along the plaza frontage.
  // Kakao Roadview 1212737322, July 2026, looking southeast.
  box('tile',-17,35,22.4,33,29,122,0xd4d1c8)
  for(let level=0;level<7;level++){
    const y=10.64+level*3.9
    if(level%2===1){
      box('base',-17,51.85,y,.92,3.17,119,0x647f8a)
      box('paint',-17,51.96,y-1.66,1.12,.17,119,0x73858b)
      for(let j=-28;j<=28;j++)box('steel',-17+j*2.08,52.36,y,.09,3.2,.085,0x959fa0)
    }else{
      for(let j=-9;j<=9;j++)box('base',-17+j*6.15,51.52,y,.13,2.16,.55,0x4c6268)
    }
    for(const end of [-78.1,44.1])box('base',end,36,y,31,2.32,.23,0x4f6468)
  }
  box('base',-43,52.46,22.4,1.24,29,12,0x425c68)
  for(let j=-3;j<=3;j++)box('steel',-43+j*2,53.13,22.4,.13,29,.15,0x99a7ad)
  for(let j=0;j<12;j++)box('steel',-43,53.13,8.5+2.5*j,.15,.14,12.2,0x99a7ad)
  box('base',-17,51.62,3.03,.24,5.6,115,0x365663)
  for(let j=-8;j<=8;j++)box('cement',-17+j*6.9,51.97,3.6,1,8,.91,0xbab6ad)
  box('paint',-17,54.3,6.42,6,.44,84,0xe0dfd6)
  box('base',-17,52.43,8.21,.36,2.35,20,0x21446a)
  b.face(nameboard(b),at(-17),x(52.63),8.21,13.7,2.16,dir*HALF)
  box('cement',-17,60,-.64,16,.19,132,0xb5afa7)
  for(const [t,end] of [[-140,-1],[70,1]]){
    // Glazed bays behind the station sign, framed by the existing piers.
    box('base',t+end*.13,-17,13.32,56,3.84,.31,0x344e59)
    box('steel',t+end*.32,-17,14.62,56,.12,.12,0x95a5a5)
    box('cement',t+end*.44,-17,11.34,57,.22,1.04,0xc5c3b9)
    for(const y of [9.5,16.8]){
      box('base',t+end*.13,-17,y,64,1.28,.31,0x4d636b)
      for(let k=-10;k<=10;k++)box('steel',t+end*.31,-17+k*3,y,.12,1.32,.1,0x9fa3a1)
    }
    for(let k=-4;k<=4;k++)box('cement',t+end*.35,-17+k*7,13.49,.53,11,.74,0xb8b4ae)
    for(let k=-4;k<4;k++)box('steel',t+end*.32,-17+(k+.5)*7,13.32,.14,3.84,.12,0x95a5a5)
    box('base',t+end*.42,-16,18.49,68,.36,.96,0x48575b)
    box('paint',t+end*.62,-16,18.96,68,.58,1.32,0xe1ded4)
    box('paint',t+end*.72,-5,14.71,18,.19,1.52,0xd7d6ca)
    box('base',t+end*.85,-5,13.32,17,2.32,.44,0x244565)
    b.face(nameboard(b),at(t+end*1.1),x(-5),13.32,13.7,2.15,end*dir>0?PI:0)
  }
  for(const [t,q,w,l] of [[-95,-13,49,62],[-11,-12,56,82],[-40,-73,43,94]]){
    box('base',t,q,19.22,w,.31,l,0x879182)
    for(const side of [-1,1])box('cement',t,q+side*w/2,19.52,.38,.94,l,0xc8c7bd)
    for(let i=-1;i<=1;i++){
      box('cement',t+i*l*.26,q,20.64,w*.68,2.62,8.2,0xd6d4ca)
      box('steel',t+i*l*.26,q,22,w*.69,.26,8.6,0xabb2ac)
    }
  }
}
