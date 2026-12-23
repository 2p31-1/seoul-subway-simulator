import type {Platform} from '../../course.ts'
import {type Batch,HALF,PI} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {underpassSteps} from '../platform-access.ts'
import {platformAccess} from '../turnout.ts'
import {stationHall} from '../concourse.ts'
import {elevated,finish,lineTwoHall,repeats,stairAxis,stairHalf,stairOffset,type Elevated} from './line2-finish.ts'

type Signs=ReturnType<typeof signs>
const ridge=7.9,over=.62
const steel=0xb9bab4,dark=0x26282a

// Ttukseom, Guui, Gangbyeon, Jamsillaru, Sindaebang, Guro Digital Complex
// and Daerim. x(u) runs inwards from the outer wall of either platform.
export function lineTwoElevated(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number){
  const look=elevated(b.course,st)!
  const a=st.d-st.half,z=st.d+st.half,axis=gap/2
  const bays=2*Math.round(st.half/6),pitch=(z-a)/bays
  const at=platformAccess(b.course,st)
  for(const apron of aprons){
    const {left,right,fence:s}=apron
    const wall=s<0?left:right,radius=Math.abs(wall-axis)
    const x=(u:number)=>wall-s*u
    const eave=f+(look.pane?3.86:4.2)
    const y=(u:number)=>eave+(ridge-eave)*u/radius
    outerWall(b,look,a,z,x,f,eave,bays,pitch,s)
    roof(b,look,a,z,x,y,radius,bays,pitch)
    for(let i=0;i<=bays;i++){
      const d=a+i*pitch
      // Beside the stairwell the posts move to the passenger side of it.
      const u=Math.abs(d-at)<8?2.86:1.02,h=y(u)-.16
      if(look.round){
        b.pole('base',d,x(u),(h+f)/2,.33,h-f,look.post)
        b.pole('rubber',d,x(u),f+.06,.345,.12,dark)
        for(const v of [1.05,2.1,3.15])b.pole('rubber',d,x(u),f+v,.333,.012,0x856c63)
      }else{
        b.box('paint',d,x(u),(h+f)/2,.25,h-f,.05,look.post)
        for(const k of [-1,1])b.box('paint',d,x(u+k*.125),(h+f)/2,.045,h-f,.25,look.post)
        b.pole('chrome',d,x(u),f+.15,.205,.3,0xc3c5c1)
      }
      b.face('shadow',d,x(u),f+.03,1.4,1.4,0,0xffffff,-HALF)
      for(const [near,far] of [[u,u+1.7],[u,u-.95]])
        b.rod('paint',b.coord(d,x(near),h-.86),b.coord(d,x(far),y(far)-.2),.055,look.beam,.12)
    }
    stairs(b,look,labels,at,x,f,left,right,s)
    ends(b,look,a,z,x,f,right-left,eave)
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*pitch
      if(Math.abs(d-at)<9.6)continue
      const far=s!==st.side
      if(i%3===0)nameBay(b,look,labels,d,x,s,f,far)
      else if(i%6===1)screen(b,labels,d,x,y,f,s)
      else if(i%6===4)guide(b,labels,d,x,y,f)
      else if(i===look.vendor)machine(b,d,x,f)
      else if(i%6===5)tidy(b,d,x,f)
    }
    lower(b,st,x,axis)
  }
  // Longitudinal bearers for the registration hangers of both roads.
  for(const q of [0,gap]){
    b.sweep('steel',a,z,[[q-.09,6.89],[q-.09,6.77],[q+.09,6.77],[q+.09,6.89]],look.beam)
    for(let i=0;i<=bays;i++){
      const top=ridge-Math.abs(q-axis)*.27-.2
      if(top>6.9)b.box('steel',a+i*pitch,q,(top+6.88)/2,.07,top-6.88,.09,look.beam)
    }
  }
}

function outerWall(b:Batch,look:Elevated,a:number,z:number,x:(u:number)=>number,f:number,eave:number,bays:number,pitch:number,s:number){
  const {sill,head}=look
  b.sweep('base',a,z,[[x(-.12),f+sill],[x(-.12),-.91]],0xb9b8ae)
  b.sweep('base',a,z,[[x(-.12),f+head],[x(-.12),eave]],look.stone?look.cladding:0xb4b4a9)
  if(look.stone){
    b.sweep('base',a,z,[[x(.14),f+.1],[x(.14),f+sill]],look.brick)
    for(const h of [.42,.74])b.sweep('rubber',a,z,[[x(.144),f+h],[x(.144),f+h+.007]],0x81675d)
  }else{
    const kind=look.upright?'upright':'brick'
    b.sweep(finish(b.kit,kind),a,z,[[x(.14),f+.1],[x(.14),f+sill]],look.brick,repeats[kind])
  }
  b.sweep('rubber',a,z,[[x(.15),f],[x(.15),f+.1]],dark)
  // The sill projects over the tile, with the glass near the outer face.
  b.sweep('paint',a,z,[[x(.17),f+sill-.045],[x(.17),f+sill+.02],[x(-.14),f+sill+.02]],look.stone?0x9a9b96:look.sash)
  b.sweep('glass',a,z,[[x(0),f+sill],[x(0),f+head]],0xc4d4d6)
  const rail=(h:number,w:number)=>b.sweep('paint',a,z,[[x(.075),f+h-w/2],[x(.075),f+h+w/2],[x(-.03),f+h+w/2]],look.sash)
  rail(sill+.05,.07);rail(head-.02,.08)
  if(look.pane)rail(sill+look.pane,.1)
  // Cream cladding folds in towards the eaves. Louvres sit in the same reveal.
  const base=look.louvre?look.louvre[0]:head
  if(base>head+.2||!look.louvre){
    const top=look.louvre?f+base:eave-.05
    b.sweep('base',a,z,[[x(.1),f+head+.02],[x(.1),f+head+.34],[x(.17),(f+head+.34+top)/2],[x(.42),top]],look.cladding)
  }
  if(look.louvre){
    const [from,to,color]=look.louvre,n=Math.round((to-from)/.12)
    b.sweep('base',a,z,[[x(.02),f+from-.05],[x(.02),eave]],0x45433e)
    for(let i=0;i<n;i++){
      const h=f+from+i*(to-from)/n,u=.1+.3*i/n
      b.sweep('base',a,z,[[x(u),h],[x(u),h+.022],[x(u-.075),h+.095]],color)
    }
  }
  const panes=5,step=pitch/panes
  for(let i=0;i<bays*panes;i++){
    const d=a+(i+.5)*step,main=i%panes===0
    b.box('paint',a+i*step,x(.03),f+(sill+head)/2,main?.19:.12,head-sill,main?.11:.062,look.sash)
    if(look.louvre&&i%2===0){
      const [from,to]=look.louvre
      b.box('base',a+i*step,x(.27),f+(from+to)/2,.05,to-from+.06,.05,look.louvre[2],0,0,-s*.24)
    }
    // Every second bay slides behind its neighbour.
    if(i%2===0){
      const top=look.pane?sill+look.pane:head
      b.box('paint',d,x(.055),f+(sill+top)/2,.05,top-sill,.052,look.sash)
    }
    if(look.stone&&i%2===0)b.box('rubber',a+i*step,x(.143),f+.57,.008,.93,.009,0x81675d)
  }
  if(look.accent===undefined)return
  // Orange chevrons at Daerim, pale blue waves at Guro Digital Complex.
  const wave=!!look.upright,u=.146
  for(let i=1;i<bays*2;i+=wave?3:2){
    const d=a+i*pitch/2
    for(let j=0;j<8;j++){
      const t=(j+.5)/8,bend=wave?.75*Math.sin(t*2.6):.62*(1-Math.abs(2*t-1))
      const kind=wave?'upright':'brick',half=wave?.75+.45*t:.36,h=(sill-.15)/8,low=f+.1+j*h
      b.quad(finish(b.kit,kind),b.coord(d+bend-half,x(u),low),b.coord(d+bend-half,x(u),low+h),
        b.coord(d+bend+half,x(u),low+h),b.coord(d+bend+half,x(u),low),look.accent,repeats[kind])
    }
  }
}

function roof(b:Batch,look:Elevated,a:number,z:number,x:(u:number)=>number,y:(u:number)=>number,radius:number,bays:number,pitch:number){
  const skin=0x8b9393,edge=radius-look.slit
  const slab=(from:number,to:number,p=a,q=z)=>{
    b.sweep('base',p,q,[[x(from),y(from)+.05],[x(to),y(to)+.05]],skin)
    b.sweep('base',p,q,[[x(from),y(from)],[x(to),y(to)]],look.deck)
  }
  const light=(from:number,to:number,p=a,q=z)=>
    b.sweep(finish(b.kit,'sheeting'),p,q,[[x(from),y(from)+.04],[x(to),y(to)+.04]],0xffffff,repeats.sheeting)
  if(look.light==='aisle'){
    slab(-over,2.2);light(2.2,3.9);slab(3.9,edge)
  }else if(look.light==='patch'){
    // Skylights and closed sheeting alternate from truss to truss.
    slab(-over,2.3);slab(4.6,6.3);slab(8.2,edge)
    for(let i=0;i<bays*2;i++){
      const p=a+i*pitch/2,q=p+pitch/2
      if(i%2){light(2.3,4.6,p,q);slab(6.3,8.2,p,q)}
      else{slab(2.3,4.6,p,q);light(6.3,8.2,p,q)}
    }
  }else slab(-over,edge)
  b.sweep('glass',a,z,[[x(edge),y(edge)+.05],[x(radius),ridge]],0xd9e9ee)
  if(look.light==='ridge'){
    b.sweep('lamp',a,z,[[x(edge-.05),y(edge)-.13],[x(edge+.12),y(edge)-.1]],0xf1f4ee)
    b.sweep('paint',a,z,[[x(edge-.13),y(edge)-.02],[x(edge-.13),y(edge)-.2],[x(edge-.05),y(edge)-.2]],look.beam)
  }
  // Fold of the eaves and a gutter on its outer edge.
  b.sweep('paint',a,z,[[x(-over),y(-over)-.17],[x(-over),y(-over)+.08],[x(-over+.1),y(-over)+.08]],0x7d857f)
  b.sweep('base',a,z,[[x(-over),y(-over)-.17],[x(-.1),y(-over)-.12]],0xc4c2b6)
  for(const u of [1.02,2.25,3.88,5.35,6.8,8.2])
    b.sweep('paint',a,z,[[x(u-.035),y(u)],[x(u-.035),y(u)-.13],[x(u+.035),y(u)-.13],[x(u+.035),y(u)]],look.beam)
  for(let i=0;i<=bays*3;i++){
    const d=a+i*pitch/3,main=i%3===0
    b.rod('paint',b.coord(d,x(0),y(0)-(main?.17:.09)),b.coord(d,x(edge),y(edge)-(main?.17:.09)),main?.12:.05,look.beam,main?.15:.09)
    if(main&&look.light==='patch'){
      // Triangulated chords below the rafters of Sindaebang.
      b.rod('paint',b.coord(d,x(.9),y(.9)-.5),b.coord(d,x(radius),6.98),.11,look.beam,.17)
      for(let j=0;j<5;j++){
        const u=1.2+j*1.55,low=(v:number)=>y(.9)-.5+(6.98-y(.9)+.5)*(v-.9)/(radius-.9)
        b.rod('paint',b.coord(d,x(u),low(u)),b.coord(d,x(u+.78),y(u+.78)-.16),.07,look.beam,.1)
        b.rod('paint',b.coord(d,x(u+.78),y(u+.78)-.16),b.coord(d,x(u+1.55),low(u+1.55)),.07,look.beam,.1)
      }
    }else if(main&&look.light==='ridge'){
      // Diagonal ties between alternate bays, as seen from the platform.
      if(i<bays*3)b.rod('paint',b.coord(d,x(1.1),y(1.1)-.2),b.coord(d+pitch,x(5.3),y(5.3)-.2),.03,look.beam,.055)
    }
  }
  if(look.light==='ridge')return
  for(const u of [1.75,4.35]){
    const h=y(u)-.42
    b.sweep('steel',a,z,[[x(u-.09),h+.06],[x(u-.09),h],[x(u+.09),h],[x(u+.09),h+.06]],0xa7aaa5)
    for(let d=a+1.2;d<z-1;d+=2.2)b.box('lamp',d,x(u),h-.03,.1,.05,1.5,0xe9f0f4)
    for(let i=0;i<=bays;i++)b.box('steel',a+i*pitch,x(u),h+.2,.035,.36,.035,look.beam)
  }
}

function stairs(b:Batch,look:Elevated,labels:Signs,d:number,x:(u:number)=>number,f:number,left:number,right:number,s:number){
  const centre=stairAxis(left,right,s),inner=stairOffset+stairHalf+.09
  underpassSteps(b,d,centre,f)
  b.box('bumps',d-7.34,centre,f+.014,2.16,.025,.4)
  // Solid tiled parapets with a granite coping, open at the top step only.
  const wall=(p:number,q:number,from:number,to:number)=>{
    const u=(from+to)/2,w=to-from,l=q-p,m=(p+q)/2
    b.box('granite',m,x(u),f+1.1,w+.05,.07,l+.05,0xc5c0b5)
    if(look.stone){b.box('base',m,x(u),f+.53,w,1.06,l,look.brick);return}
    const kind=look.upright?'upright':'brick',key=finish(b.kit,kind),t=repeats[kind]
    if(l>w)for(const v of [from,to])b.sweep(key,p,q,[[x(v),f],[x(v),f+1.065]],look.brick,t)
    else for(const e of [p,q])b.quad(key,b.coord(e,x(from),f),b.coord(e,x(from),f+1.065),b.coord(e,x(to),f+1.065),b.coord(e,x(to),f),look.brick,t)
  }
  wall(d-7,d+7.1,inner-.07,inner+.09)
  wall(d+7,d+7.16,.16,inner+.09)
  for(const u of [stairOffset-.94,stairOffset+.94]){
    b.pipe('chrome',d-6.9,d+6.9,x(u),f+.86,.024,0xd6d7d3)
    for(let i=-3;i<=3;i++)b.box('steel',d+i*2.2,x(u),f+.8,.05,.12,.03,steel)
  }
  b.box('rubber',d-7.15,centre,f+2.42,2.35,.5,.16,dark)
  b.face(labels.exit,d-7.235,centre,f+2.42,2.28,.47,0)
  for(const u of [stairOffset-.9,stairOffset+.9])b.box('steel',d-7.15,x(u),f+3.35,.035,1.4,.035,steel)
}

function ends(b:Batch,look:Elevated,a:number,z:number,x:(u:number)=>number,f:number,width:number,eave:number){
  for(const d of [a,z]){
    b.box('cement',d,x(width/2),(f-1.36)/2,width,f+1.36,.14,0x8b8a86)
    const span=width-.62,u=span/2+.1
    const kind=look.upright?'upright':'brick'
    b.quad(look.stone?'base':finish(b.kit,kind),b.coord(d,x(.1),f),b.coord(d,x(.1),f+look.sill),
      b.coord(d,x(.1+span),f+look.sill),b.coord(d,x(.1+span),f),look.brick,repeats[kind])
    b.box('glass',d,x(u),f+(look.sill+look.head)/2,span,look.head-look.sill,.04,0xc4d4d6)
    b.box('base',d,x(u),(f+look.head+eave+.2)/2,span,eave+.2-f-look.head,.1,look.cladding)
    for(let i=0;i<=4;i++)b.box('paint',d,x(.1+i*span/4),f+(look.sill+look.head)/2,.07,look.head-look.sill,.12,look.sash)
    for(const h of [look.sill,look.head])b.box('paint',d,x(u),f+h,span,.08,.15,look.sash)
    b.rod('paint',b.coord(d,x(-over),eave-.32),b.coord(d,x(9.3),ridge-.12),.13,0x8d9792,.22)
  }
}

function nameBay(b:Batch,look:Elevated,labels:Signs,d:number,x:(u:number)=>number,s:number,f:number,far:boolean){
  const plaque=labels.plaque,width=plaque?.width??3.4,height=plaque?.height??.68,u=.31
  b.box('paint',d,x(u-.035),f+1.76,.05,.2,width+.04,0x1d6f46)
  b.face(labels.nameFor(far),d,x(u),f+1.76,width,height,-s*HALF)
  for(const k of [-1,1])b.box('steel',d+k*width*.36,x(u-.075),f+.84,.055,1.68,.055,steel)
  if(look.seat==='shells'){
    // Green shells bolted to a low plinth faced in orange tile.
    b.box('base',d,x(.57),f+.15,.42,.3,4.3,0xb4552d)
    b.box('granite',d,x(.57),f+.32,.5,.045,4.4,0x8f8a82)
    for(let i=0;i<7;i++){
      const at=d+(i-3)*.6
      b.box('paint',at,x(.63),f+.44,.4,.06,.44,0x1f8a48,0,0,s*.09)
      b.box('paint',at,x(.42),f+.66,.055,.42,.42,0x1f8a48,0,0,s*.2)
    }
  }else if(look.seat==='tiled'){
    for(const [v,h,w] of [[.52,.4,.44],[.3,.78,.12]])b.box('base',d,x(v),f+h,w,.11,2.1,0xb4602f)
    b.box('base',d,x(.44),f+.17,.34,.34,1.5,0x8f4a28)
  }else{
    const metal=look.seat==='metal'
    for(let i=0;i<3;i++)b.box(metal?'steel':'base',d,x(.42+i*.13),f+.44,.115,.045,2.1,metal?0xb6bab8:0x8c5f3a)
    if(metal)b.box('steel',d,x(.33),f+.72,.04,.16,2.1,0xb6bab8)
    for(const k of [-1,1])b.box('steel',d+k*.8,x(.55),f+.21,.38,.42,.06,0x777b7b)
  }
  b.face('shadow',d,x(.62),f+.026,1.3,4.4,0,0xffffff,-HALF)
}

export function screen(b:Batch,labels:Signs,d:number,x:(u:number)=>number,y:(u:number)=>number,f:number,s:number){
  const u=3.6,h=f+2.72
  b.box('rubber',d,x(u),h,2.45,.72,.17,0x202327)
  for(const o of [-1,1]){
    b.face(labels.led,d+o*.09,x(u),h,2.35,.64,o>0?PI:0)
    const v=u-s*o*.8
    b.box('rubber',d,x(v),(y(v)+h)/2-.05,.045,y(v)-h-.1,.045,0x303234)
  }
}

export function guide(b:Batch,labels:Signs,d:number,x:(u:number)=>number,y:(u:number)=>number,f:number){
  const u=3.6,h=f+2.7
  b.box('base',d,x(u),h,2.5,.5,.11,0xd9d8cd)
  for(const o of [-1,1]){
    b.face(labels.platform,d+o*.06,x(u),h,2.4,.45,o>0?PI:0)
    b.box('rubber',d,x(u+o*.95),(y(u+o*.95)+h)/2-.05,.03,y(u+o*.95)-h-.1,.03,0x3a3c3e)
  }
}

export function machine(b:Batch,d:number,x:(u:number)=>number,f:number){
  b.box('paint',d,x(.62),f+.94,.78,1.82,1.06,0x24806f)
  // Lit shelves behind glass, with the coin panel at the right.
  b.box('light',d-.14,x(1.012),f+1.28,.012,.92,.7,0xb9c6c2)
  for(let i=0;i<3;i++){
    b.box('rubber',d-.14,x(1.02),f+.9+i*.3,.02,.03,.7,0x3a4342)
    for(let j=0;j<6;j++)b.pole('paint',d-.43+j*.116,x(1.022),f+1.02+i*.3,.034,.19,[0xa8443a,0x3f6f9f,0xc3a24a,0xd5d6cf,0x4d8a58][(i*4+j*3)%5])
  }
  b.box('steel',d+.37,x(1.02),f+1.25,.03,.62,.2,0xa3a8a6)
  b.box('rubber',d-.1,x(1.02),f+.42,.03,.2,.62,0x222828)
  b.box('rubber',d,x(.62),f+.03,.8,.06,1.08,dark)
  b.face('shadow',d,x(.7),f+.026,1.7,2,0,0xffffff,-HALF)
}

// Hydrant cabinet, extinguisher and the emergency telephone box.
export function tidy(b:Batch,d:number,x:(u:number)=>number,f:number){
  b.box('steel',d,x(.21),f+.62,.14,.94,1.16,0xb2b4b0)
  b.box('rubber',d,x(.283),f+.62,.006,.9,.012,0x5c605e)
  b.box('light',d+.36,x(.285),f+.98,.01,.07,.07,0xc93a2e)
  b.pole('paint',d-.95,x(.34),f+.3,.085,.46,0xbe2f25)
  b.pole('rubber',d-.95,x(.34),f+.58,.035,.12,dark)
}

// The ticket hall below the platforms, clad in concrete with a glazed band.
function lower(b:Batch,st:Platform,x:(u:number)=>number,axis:number){
  const half=lineTwoHall,a=st.d-half,z=st.d+half
  // The ledge narrows beside the steps to stay out of their opening.
  for(const [u,v,q] of [[st.d-st.half,st.d-7,.75],[st.d-7,st.d+7,stairOffset-stairHalf-.03],[st.d+7,st.d+st.half,.75]])
    b.sweep('cement',u,v,[[x(-.12),-.91],[x(-.12),-1.48],[x(q),-1.48]],0x94948d,1.85)
  b.sweep('cement',a,z,[[x(.22),-1.48],[x(.22),-2.2]],0xc0beb3,2)
  b.sweep('cement',a,z,[[x(.22),-3.7],[x(.22),-4.93],[axis,-4.93]],0xc0beb3,2)
  // Real glass where the ticket hall has windows behind it.
  const hall=stationHall(st),[from,to]=hall?.windows?[hall.a,hall.z]:[z,z]
  for(const [key,u,v,color] of [['steel',a,from,0x4d646b],['glass',from,to,0x6d868d],['steel',to,z,0x4d646b]] as const)
    if(v>u)b.sweep(key,u,v,[[x(.19),-2.2],[x(.19),-3.7]],color)
  for(let j=-28;j<=28;j++)b.box('base',st.d+j*1.73,x(.16),-2.95,.07,1.6,.07,0x5b5650)
  for(const h of [-2.2,-3.7])b.sweep('base',a,z,[[x(.1),h-.05],[x(.1),h+.05],[x(.22),h+.05]],0xb3b1a7)
}
