import {platformDetails} from './platform-details.ts'
import type {Course,Platform} from '../course.ts'
import {HALF,PI,type Batch} from './geometry.ts'
import {guroLayout} from './guro-yard.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'
import {passingRails} from './stations/platform-backs.ts'

type Signs=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
const half=105
const metal=0xadb5bb,steel=0x68727a,stone=0xbbbbb5,navy=0x25498c

// OSM ways 315166232, 315166263, 315166262 and 624851874. The latter
// two share an edge. Road 1 runs BETWEEN the two single-faced platforms.
// Use the actual player-relative offsets, including the express variants.
export function sindorimAprons(c:Course,st:Platform):Apron[]{
  const p=guroLayout(c,st.d)!.positions,s=c.dir,e=st.edge
  const span=(a:number,b:number,fence:number)=>({left:Math.min(a,b),right:Math.max(a,b),fence})
  return [
    span(p[0]+s*e,p[0]+s*13.18,s),
    span(p[0]-s*(e+.23),p[2]+s*e,s),
    span(p[4]-s*e,p[7]+s*e,0)
  ]
}

// The two older slabs continue east under the roads toward Yeongdeungpo.
// Beyond the closures there are no service doors or passenger canopies.
// Esri World Imagery z18/223471–2/101568. Endpoints and widths estimated.
function ends(b:Batch,st:Platform,p:Apron,i:number,f:number){
  const s=b.course.dir,mid=(p.left+p.right)/2,w=p.right-p.left
  for(const end of [-1,1]){
    const d=st.d+end*s*half
    b.box('cement',d,mid,(f-.41)/2,w,f+.41,.16,0x797b78)
    for(const h of [.19,.71,1.21])b.box('steel',d,mid,f+h,w,.055,.063,metal)
    for(let j=0;j<=8;j++)b.box('steel',d,mid+(w-.12)*(j/8-.5),f+.62,.068,1.24,.066,steel)
  }
  if(!i){
    // Platform 1 overhangs the northern retaining wall of the track bed.
    const outside=(s>0?p.right:p.left)-s*.16
    b.sweep('cement',st.d-half,st.d+half,[[outside,-6.1],[outside,.3],[outside-s*.31,.3],[outside-s*.31,-6.1]],0x979998,2)
    for(const d of [st.d-half,st.d+half])
      b.box('cement',d,mid,-3.245,w,5.69,.16,0x797b78)
    for(let t=-100;t<=100;t+=10)
      b.box('cement',st.d+t,mid,-1.27,w,1.81,.77,0x888988)
    return
  }
  const a=st.d-half*s,z=st.d-231*s,l=p.left+.33,r=p.right-.33
  b.sweep('cement',Math.min(a,z),Math.max(a,z),[[l,-.47],[l,f-.14],[r,f-.14],[r,-.47]],0x84857f,2.3)
  for(let j=1;j<=6;j++){
    const d=a-s*j*18
    for(const x of [l+.22,r-.22])b.box('cement',d,x,f+.035,.24,.35,.28,0x979790)
  }
  b.box('cement',z,mid,(f-.55)/2,r-l,f+.27,.13,0x787977)
}

// Platform 1 has a glazed wall behind it. The old island facing it keeps
// hooped rails with yellow and blue boards above them (#20102, 2026-08).
// Incheon -> Yeoncheon, 52:50–53:05.
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3170s
function backWall(b:Batch,st:Platform,p:Apron,i:number,f:number){
  if(!p.fence)return
  const a=st.d-half,z=st.d+half,s=p.fence,x=(s>0?p.right:p.left)-s*.095
  if(i){
    passingRails(b,x-s*.72,s,a,z,f,false)
    for(let j=0;j<56;j++)b.box('paint',a+1.9+3.68*j,x-s*.02,f+1.4,.045,.42,3.6,j%3===1?navy:0xc9b25e)
    return
  }
  b.sweep('base',a,z,[[x-s*.07,f],[x-s*.07,f+1.28],[x+s*.07,f+1.28],[x+s*.07,f]],0x838b92)
  const height=3.23
  b.sweep('glass',a,z,[[x,f+1.28],[x,f+height]],0x89aeb6)
  for(const h of [1.28,height])b.sweep('steel',a,z,[[x-.09,f+h],[x-.08,f+h+.08],[x+.09,f+h+.08],[x+.09,f+h]],metal)
  for(let j=0;j<84;j++)b.box('steel',a+2.5*j,x,f+height/2,.19,height,.071,metal)
  // White service rooms and a shop stand against this wall (#2180, #23868).
  const at=(t:number)=>st.d+b.course.dir*t
  for(const [u,v,shop] of [[24,38,0],[41,47,1],[-74,-60,0],[-57,-51,1]]){
    const d=at((u+v)/2),q=x-s*1.12,l=v-u
    b.box('base',d,q,f+1.36,2,2.72,l,shop?0x8fa694:0xdcdad2)
    b.box('base',d,q-s*1.01,f+(shop?2.4:.09),.03,shop?.6:.18,l-.02,shop?0xc9703a:0x4b4d4e)
    if(shop)b.box('glass',d,q-s*1.01,f+1.12,.03,1.75,l-.9,0xa9bfc0)
    else for(const o of [-1,1])b.box('steel',d+o*l*.23,q-s*1.01,f+1.05,.03,2.1,.95,0xb9bab5)
  }
}

// One ascending stair and a glazed lift core per platform. Keep the roof
// and the bridge slab open above the stairs.
function access(b:Batch,st:Platform,x:number,f:number,labels:Signs){
  const s=b.course.dir,at=(t:number)=>st.d+t*s
  const start=-24,length=15,rise=8.32-f
  for(let j=0;j<44;j++){
    const h=rise*(j+1)/44,d=at(start+(j+.5)*length/44)
    b.box('cement',d,x,f+h*.5,2.72,h,length/44+.002,stone)
    b.box('steel',d-s*.14,x,f+h,2.72,.025,.068,steel)
  }
  for(const o of [-1,1]){
    const q=x+o*1.39
    for(const y of [.28,.96])
      b.rod('steel',b.coord(at(start),q,f+y),b.coord(at(start+length),q,8.32+y),.043,metal)
    for(let j=0;j<=14;j++)
      b.box('steel',at(start+length*j/14),q,f+.51+rise*j/14,.051,1.01,.05,steel)
    b.box('steel',at(start-1),x+o*.89,4.13,.043,1.04,.043,metal)
    b.box('steel',at(1.6),x+o*1.23,4.78,.132,7.16,2.45,metal)
  }
  b.box('rubber',at(start-1),x,f+2.38,2.64,.63,.13,0x192537)
  b.face(labels.exit,at(start-1.08),x,f+2.38,2.55,.58,s>0?0:PI)
  b.box('bumps',at(start-1.28),x,f+.017,2.76,.031,.33)
  b.box('glass',at(1.6),x,4.78,2.35,7.16,2.36,0x73939f)
  for(const o of [-1,1]){
    b.box('steel',at(2.82),x+o*.54,f+1.06,1.065,2.12,.052,0x878e93)
    for(const h of [2.23,4.08,5.86])b.box('base',at(1.6),x,f+h,2.48,.087,2.52,steel)
  }
}

// The main roof is a turquoise space frame under ribbed sheets, with a strip
// of skylights along the ridge and rows of round posts near the edges (#2180,
// #23868, #52927–9, #19174, #27559). The Yeongdeungpo ends of both islands
// have plain wings on blue box posts (#19173, #30324, #26680). Sizes are read
// against the 2.1 m doors, and the change between the two is estimated.
const deck=0x6c8a92,chord=4.52,change=-46
function spaceFrame(b:Batch,cyan:number,x:number,w:number,at:(t:number)=>number,u:number,v:number,open:(t:number,q:number)=>boolean){
  const a=Math.min(at(u),at(v)),z=Math.max(at(u),at(v)),e=w/2+.21,rim=e-.5
  const top=(q:number)=>6.12-.52*Math.abs(q)/e
  for(const o of [-1,1]){
    b.sweep('roof-deck',a,z,[[x+o*.62,top(.62)+.04],[x+o*e,top(e)+.04]],deck,.8,8)
    b.sweep('base',a,z,[[x+o*.62,top(.62)+.13],[x+o*e,top(e)+.13],[x+o*e,top(e)-.1]],0x868b9b,2)
    b.sweep('steel',a,z,[[x+o*.62,top(.62)-.05],[x+o*.62,top(.62)+.22],[x+o*.7,top(.7)+.22]],metal)
  }
  b.sweep('glass',a,z,[[x-.66,top(.62)+.18],[x,top(0)+.24],[x+.66,top(.62)+.18]],0xdfeae8)
  const bays=5,cell=2*rim/bays,n=Math.round((v-u)/2.5),pitch=(v-u)/n
  const node=(i:number,j:number)=>b.coord(at(u+i*pitch),x-rim+j*cell,chord)
  const apex=(i:number,j:number)=>{const q=(j+.5)*cell-rim;return b.coord(at(u+(i+.5)*pitch),x+q,top(q)-.05)}
  const strip=(q:number,y:number,r:number,p=a,t=z)=>b.sweep('paint',p,t,[[x+q-r,y-r],[x+q-r,y+r],[x+q+r,y+r],[x+q+r,y-r],[x+q-r,y-r]],cyan,1,8)
  for(let j=0;j<bays;j++){const q=(j+.5)*cell-rim;strip(q,top(q)-.05,.034)}
  for(let i=0;i<n;i++)for(let j=0;j<=bays;j++){
    const m=u+(i+.5)*pitch
    if(!open(m,j*cell-rim))b.rod('paint',node(i,j),node(i+1,j),.036,cyan,.072)
  }
  for(let i=0;i<=n;i++)for(let j=0;j<bays;j++){
    const q=(j+.5)*cell-rim
    if(!open(u+i*pitch,q))b.rod('paint',node(i,j),node(i,j+1),.032,cyan,.064)
    if(i===n||open(u+(i+.5)*pitch,q))continue
    for(const [k,l] of [[i,j],[i+1,j],[i,j+1],[i+1,j+1]])b.rod('paint',node(k,l),apex(i,j),.026,cyan,.052)
  }
}
function wings(b:Batch,cyan:number,x:number,w:number,at:(t:number)=>number,u:number,v:number){
  const a=Math.min(at(u),at(v)),z=Math.max(at(u),at(v)),e=w/2+.21,low=4.78,high=5.5,y=(q:number)=>low+(high-low)*q/e
  for(const o of [-1,1]){
    b.sweep('roof-deck',a,z,[[x,low+.2],[x+o*e,high+.2]],deck,.8,8)
    b.sweep('base',a,z,[[x,low+.3],[x+o*e,high+.3],[x+o*e,high-.02]],0x5d8794,2)
    for(const q of [1.7,3.2,e-.12])b.sweep('paint',a,z,[[x+o*q-.05,y(q)+.2],[x+o*q-.05,y(q)+.07],[x+o*q+.05,y(q)+.07],[x+o*q+.05,y(q)+.2]],cyan,1,8)
  }
  b.sweep('paint',a,z,[[x-.16,low+.2],[x-.16,low-.24],[x+.16,low-.24],[x+.16,low+.2]],cyan,1,8)
  const n=Math.round((v-u)/3.2)
  for(let i=0;i<=n;i++)for(const o of [-1,1]){
    const d=at(u+.12+(v-u-.24)*i/n)
    b.rod('paint',b.coord(d,x,low-.02),b.coord(d,x+o*(e-.05),high+.1),.065,cyan,.2)
  }
}

function canopy(b:Batch,st:Platform,p:Apron,f:number,labels:Signs,bench:Bench){
  const cyan=platformDetails(b.course.line.code,st.stop.code,0).ceiling??0x4f939c
  const s=b.course.dir,x=(p.left+p.right)/2,w=p.right-p.left,first=w>11
  const active=Math.min(Math.abs(p.left-st.edge),Math.abs(p.right+st.edge))<.01
  const at=(t:number)=>st.d+t*s
  // Stairs rise through the frame, and the lift beside them.
  const open=(t:number,q:number)=>t>-24&&t<4.4&&Math.abs(q)<1.75
  const from=first?-half:change
  if(!first)wings(b,cyan,x,w,at,-half,change)
  // The sheets stop on both sides of the stairwell. The frame carries on.
  const solid=(u:number,v:number)=>spaceFrame(b,cyan,x,w,at,u,v,open)
  solid(from,-22);solid(-7.6,half)
  const e=w/2+.21,d0=at(-14.8)
  for(const o of [-1,1]){
    const l=x+o*1.75,r=x+o*e
    b.sweep('base',d0-7.2,d0+7.2,[[l,6],[l,6.12],[r,5.73],[r,5.6],[l,6]],0x868b9b)
    b.sweep('roof-deck',d0-7.2,d0+7.2,[[l,5.99],[r,5.59]],deck,.8,8)
    for(const [q,y] of [[1.85,chord],[e-.5,chord],[1.85,5.9],[e-.3,5.55]])
      b.sweep('paint',d0-7.2,d0+7.2,[[x+o*q-.04,y-.04],[x+o*q-.04,y+.04],[x+o*q+.04,y+.04],[x+o*q+.04,y-.04],[x+o*q-.04,y-.04]],cyan)
    for(let j=0;j<=4;j++){
      const d=d0-7+3.5*j
      b.rod('paint',b.coord(d,x+o*1.85,chord),b.coord(d,x+o*(e-.5),chord),.032,cyan,.064)
      if(j<4)b.rod('paint',b.coord(d,x+o*1.85,chord),b.coord(d+1.75,x+o*(e-.3),5.5),.028,cyan,.056)
    }
    // Lamps run along both edges, above the door heads (#20102, #30324).
    const lamp=x+o*(w/2-1.21)
    b.sweep('base',st.d-half,st.d+half,[[lamp-.09,chord-.12],[lamp-.09,chord-.2],[lamp+.09,chord-.2],[lamp+.09,chord-.12]],0xb5b9b8)
    for(let d=st.d-half+1.42;d<st.d+half;d+=2.91)b.box('lamp',d,lamp,chord-.23,.13,.047,2.6,0xe5ebf2)
  }
  // Round posts stand in two rows, 2.4 m from the edges.
  for(let t=from+4;t<half-1;t+=12)for(const o of [-1,1]){
    const d=at(t),q=x+o*(w/2-2.4)
    if(Math.abs(t+30)<1.4||Math.abs(t-9)<1.4)continue
    b.pole('paint',d,q,(f+chord)/2,.19,chord-f,0x63aeb0)
    b.pole('paint',d,q,f+1.5,.197,.3,0xc9682f)
    b.pole('paint',d,q,f+1.2,.197,.3,0x2f5f8f)
    b.box('cement',d,q,f+.1,.56,.2,.56,0x7d7c78)
    for(const k of [-1,1])b.face(labels.pole,d,q+k*.205,f+2.15,.3,.82,k*HALF)
  }
  if(!first)for(let t=-half+5;t<change;t+=9.6){
    const d=at(t)
    b.box('paint',d,x,(f+4.6)/2,.42,4.6-f,.62,cyan)
    b.box('paint',d,x,f+1.05,.45,2.1,.65,0x2c5f86)
    for(const k of [-1,1])b.face(labels.pole,d,x+k*.235,f+1.62,.34,.454,k*HALF)
  }
  for(let t=-102;t<102;t+=6){
    if(t>=-30&&t<=3)continue
    const m=at(t+3)
    if(t%18===0){
      b.box('base',m,x,f+2.58,.12,.79,3.54,steel)
      for(const o of [-1,1]){
        b.box('steel',m+o*1.16,x,4.13,.05,1.32,.05,metal)
        b.face(labels.nameFor(o===st.side),m,x+o*.066,f+2.58,3.44,.717,o*HALF)
      }
    }else if((t+108)%18===6)bench(m,x,p.fence||s)
    else if(active){
      const q=x-st.side*1.67,screen=(t+108)%36===12
      b.box('rubber',m,q,f+2.55,2.44,screen?.74:.55,.17,0x202426)
      for(const o of [-1,1]){
        b.face(screen?labels.led:labels.platform,m+o*.089,q,f+2.55,2.34,screen?.66:.475,o>0?PI:0)
        b.box('steel',m,q+o*.78,4.1,.045,1.1,.045,steel)
      }
    }
  }
  // Both islands are laid with green tiles between grey borders (#30324,
  // #30326, #3249). Platform 1 is plain grey (#2180).
  if(!first)b.sweep('paving-open',st.d-half+.2,st.d+half-.2,[[p.left+1.3,f+.005],[p.right-1.3,f+.005]],0x97a69f,2.12)
}

// OSM 553675216. The glazed concourse spans all six roads. Its short
// elliptical upper volume and the longitudinal entrance on the southeast
// side are estimated from the aerial image and cab footage.
function concourse(b:Batch,st:Platform,aprons:Apron[],f:number){
  const s=b.course.dir,at=(t:number)=>st.d+t*s
  const p=guroLayout(b.course,st.d)!.positions
  const north=p[0]+s*14,south=p[10]-s*9.4,x=(north+south)/2,w=Math.abs(south-north)
  const d=at(-9.5)
  const slab=(u:number,v:number,l:number,r:number)=>{
    b.box('cement',at((u+v)/2),(l+r)/2,7.89,Math.abs(r-l),.86,v-u,stone)
  }
  slab(-35,-24,north,south);slab(-8,16,north,south)
  let last=north
  for(const {left,right} of aprons){
    const m=(left+right)/2
    slab(-24,-8,last,m+s*1.59)
    last=m-s*1.59
    for(const t of [-30,9]){
      for(const o of [-1,1]){
        const q=m+o*2.29
        b.pole('base',at(t),q,(f+7.46)/2,.52,7.46-f,0xdcdddb)
        for(let h=1.4;h<5.6;h+=1.4)b.pole('base',at(t),q,f+h,.523,.02,0x85898b)
        b.pole('base',at(t),q,f+.08,.54,.16,0x2d2f31)
      }
    }
  }
  slab(-24,-8,last,south)
  for(const t of [-34,-28,-6,1,8,15])b.box('steel',at(t),x,7.27,w,.38,.45,steel)
  b.box('base',d,x,13.44,w+.86,.52,51.88,0xbab9b2)
  for(const o of [-1,1]){
    const end=at(-9.5+25.5*o),out=s*o
    b.box('steel',end,x,10.8,w,4.98,.19,0x446475)
    b.box('glass',end+out*.14,x,11.13,w,3.87,.047,0x799dad)
    b.box('base',end+out*.18,x,8.8,w,.96,.24,metal)
    for(const h of [9.23,12.99])b.box('steel',end+out*.22,x,h,w,.114,.15,metal)
    // Project the main bay fins and sun shelf out to the roof drip line.
    b.box('paint',end+out*.31,x,8.64,w,.22,.04,navy)
    b.box('steel',end+out*.32,x,11.74,w,.094,.24,stone)
    for(let j=0;j<=40;j++){
      const main=j%5===0
      const q=x+w*(j/40-.5)
      if(main)b.box('steel',end+out*.29,q,11.11,.25,3.83,.29,metal)
      else b.box('steel',end+out*.24,q,11.11,.115,3.83,.16,metal)
    }
    const side=x+o*w/2
    b.box('steel',d,side,10.72,.32,4.8,51,0x476777)
    for(let j=-24;j<=24;j+=2)b.box('paint',d+j,side+o*.2,10.72,.24,4.93,.12,metal)
    b.box('cement',d,side,3.28,.73,8.44,51,0x9e9e99)
  }
  // An elliptical clerestory over the northern half of the concourse.
  const lantern=north-11.7*s
  for(let j=0;j<28;j++){
    const a=j*PI/14,z=(j+1)*PI/14
    const point=(v:number,y:number)=>b.coord(d+10.7*Math.sin(v),lantern+13.1*Math.cos(v),y)
    b.rod('steel',point(a,14.46),point(z,14.46),.78,0x647989,.227)
    b.rod('base',point(a,15.23),point(z,15.23),.14,stone,.38)
    b.rod('steel',point(a,13.65),point(a,15.22),.085,metal)
  }
  for(let i=-24;i<=24;i++){
    const span=21.4*Math.sqrt(1-(i/24.5)**2)
    b.box('base',d,lantern+i*.535,15.24,.545,.21,span,0xcac9c0)
  }
  const wing=south+4*s
  b.box('base',at(34),wing,9.81,7.93,4.71,36,0x66808c)
  b.box('cement',at(34),wing,12.35,8.33,.38,36.37,stone)
  // Continue the concourse sill and stripe along the entrance gallery.
  b.box('base',at(34),wing,8.42,8.01,1.76,36.04,metal)
  b.box('paint',at(34),wing,8.64,8.03,.22,36.08,navy)
  b.box('steel',at(34),wing,11.74,8.13,.114,36.04,metal)
  for(let i=17;i<=52;i+=2)b.box('steel',at(i),wing,9.82,8.07,4.71,.15,metal)
  for(const t of [21,34,49])b.box('cement',at(t),wing,3.19,1.12,8.54,1.19,stone)
}

export function sindorimStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,_gap:number,bench:Bench){
  for(const [i,p] of aprons.entries()){
    ends(b,st,p,i,f)
    backWall(b,st,p,i,f)
    access(b,st,(p.left+p.right)/2,f,labels)
    canopy(b,st,p,f,labels,bench)
  }
  concourse(b,st,aprons,f)
}
