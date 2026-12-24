// The two island platforms are shared by Lines 1 and 4. The opposite
// face serves the same compass direction. See docs/seoul-geumjeong.md.
import type {Color} from 'three'
import {smoothstep} from '../lines.ts'
import type {Course,Platform} from '../course.ts'
import {type Batch,HALF,PI} from './geometry.ts'
import type {signs} from './signs.ts'
import type {Apron} from './openStation.ts'
import {supports,support} from './catenary.ts'
import {gapAt} from './way.ts'
import {stationSurvey} from './station-survey.ts'

const width=7.5
const run=134

export function geumjeongAprons(c:Course,st:Platform,gap:number):Apron[]{
  const s=c.line.code==='K4'?1:-1
  const left=s>0?st.edge:-st.edge-width,right=left+width
  // Fence marks the companion line, where openStation owns the static
  // doors. Only the player's own face gets the animated door leaves.
  return [{left,right,fence:s},{left:gap-right,right:gap-left,fence:-s}]
}

// The generic map still supplies the more distant tracks. The playable
// centre lines differ for all four approaches, so project into the active
// course before testing whether a scenery road overlaps the local model.
export function geumjeongMapped(c:Course,x:number,z:number){
  if(Math.abs(x+3060)>100||Math.abs(z-21495)>155)return false
  const st=c.stations.find(s=>s.stop.name==='금정')
  if(st?.layout!=='twin')return false
  const p=c.frame(st.d),dx=x-p.x,dz=z-p.z
  const side=dz*p.dx-dx*p.dz
  const offset=st.side>0?3.2:width+2*st.edge+3.65
  return Math.abs(dx*p.dx+dz*p.dz)<run&&side> -offset&&side<gapAt(c,st.d)+offset
}

// End nodes of the mapped yard immediately outside the station cut,
// north then south, in track order looking toward Gunpo (seoul-yards.bin).
const throats=[
  [[-3091,21361.5],[-3100,21371],[-3104.4,21370.4],[-3108.2,21372.7],[-3113.2,21373],[-3127.7,21369.1]],
  [[-2995.6,21617.5],[-3009.2,21612.4],[-3013.5,21614.6],[-3017.5,21616.3],[-3022.2,21618.6],[-3031.4,21628.4]]
]

// The yard is drawn in world space. Project the shared node onto the
// active line, including the approach curvature, not its tangent at the stop.
function project(c:Course,d:number,x:number,z:number){
  for(let i=0;i<4;i++){
    const p=c.frame(d)
    d+=(x-p.x)*p.dx+(z-p.z)*p.dz
  }
  const p=c.frame(d)
  return {d,x:(z-p.z)*p.dx-(x-p.x)*p.dz,y:p.y}
}

// The secondary tracks use a rail top .593 m above their formation.
// Blend only this short section so the same yard node has one elevation
// even when the two sides of a tile are loaded in a different order.
export function geumjeongLevel(c:Course,x:number,z:number,y:number){
  if(Math.abs(x+3060)>125||Math.abs(z-21495)>211)return y
  const st=c.stations.find(s=>s.stop.name==='금정')
  if(st?.layout!=='twin')return y
  const p=project(c,st.d,x,z)
  const offset=st.side>0?0:width+2*st.edge
  if(p.x< -offset-3.5||p.x>gapAt(c,st.d)+offset+3.5)return y
  const t=1-smoothstep(145,204,Math.abs(p.d-st.d))
  return y+(p.y-.593-y)*t
}

// Line 1 has the two through tracks between its own. They run into its
// pair on either side of the station, this far from the running road.
const merged=(c:Course,d:number,r:number)=>gapAt(c,d)*(1-smoothstep(134,258,r))/3
/** Offsets of the through tracks where they join Line 1. */
export function geumjeongThrough(c:Course,d:number):number[]{
  if(c.line.code==='K4')return []
  const st=c.nearest(d),r=Math.abs(d-st.d)
  if(r>258||st.stop.name!=='금정'||st.layout!=='twin')return []
  const x=merged(c,d,r)
  return [x,gapAt(c,d)-x]
}

type Signs=ReturnType<typeof signs>
function transferRoad(b:Batch,d:number,roads:number[],index:number){
  const c=b.course,x=roads[index],gap=gapAt(c,d)
  // Line 1 compresses to one pair beyond the station. Ease both scenery
  // through tracks into that pair. The other tracks meet the mapped yard.
  const merge=c.line.code!=='K4'&&(index===2||index===3)
  const end=(s:number)=>{
    if(merge)return {d:d+s*258,x:0}
    const [u,v]=throats[s*c.dir<0?0:1][c.dir>0?index:5-index]
    return project(c,d,u,v)
  }
  const left=end(-1),right=end(1),a=left.d,z=right.d
  const shift=(at:number)=>{
    const r=Math.abs(at-d)
    if(r<=105)return 0
    if(merge){
      const q=merged(c,at,r)
      return (x<gap/2?q:gapAt(c,at)-q)-x
    }
    const tip=at<d?left:right
    return (tip.x-x)*smoothstep(105,Math.abs(tip.d-d),r)
  }
  // Extend the side walls well below the cut terrain. Hide the turnout
  // ballast under the main bed where the common sleepers take over.
  const sink=(at:number)=>merge?.26*smoothstep(169,228,Math.abs(at-d)):0
  b.sweep('cement',a,z,[[x-2.16,-9],[x-2.02,-.56],[x+2.02,-.56],[x+2.16,-9]],0x89847c,2,2,shift)
  b.sweep('stone',a,z,[[x-1.91,-.59],[x-1.39,-.27],[x+1.39,-.27],[x+1.91,-.59]],0x74685f,1.65,2,shift,undefined,false,undefined,0,(at,_,y)=>y-sink(at))
  for(let t=a+.26;t<z;t+=.72){
    const q=x+shift(t)
    if(merge&&Math.min(q,gapAt(c,t)-q)<1.45)continue
    b.box('sleeper',t,q,-.191,2.35,.14,.22,0x807369,Math.atan(shift(t-.5)-shift(t+.5)))
  }
  for(const offset of [-.751,.751]){
    const q=x+offset
    b.sweep('steel',a,z,[[q-.046,-.13],[q-.036,0],[q+.036,0],[q+.046,-.13]],0xa69992,1,1.5,shift)
  }
  for(const h of [5.19,5.96])b.sweep('steel',a,z,[[x-.017,h],[x,h+.029],[x+.017,h],[x-.017,h]],0x443d34,1,2,shift,undefined,false,undefined,0,
    (at,_,y)=>y-(merge?0:.593*smoothstep(105,Math.abs((at<d?a:z)-d),Math.abs(at-d))))
}

function transferDoors(b:Batch,st:Platform,labels:Signs,number:number,x:number,s:number,f:number){
  const a=st.d-101,z=st.d+101
  const color=number===2||number===3?0x204e9a:0x50a6c1
  const top=f+2.27,board=labels.geumjeong?.[number-1]
  const slab=x-s*.18
  b.sweep('base',a,z,[[slab-s*.12,top],[slab-s*.12,top+.65],[slab+s*.12,top+.65],[slab+s*.12,top],[slab-s*.12,top]],0xbcbfc1)
  for(const u of [-1,1]){
    const q=slab+u*.125
    b.sweep('paint',a,z,[[q,top+.063],[q,top+.11]],color)
  }
  b.sweep('bumps',a,z,[[x-s*.77,f+.014],[x-s*.47,f+.014]],0xffffff,.304,2)
  b.sweep('paint',a,z,[[x-s*.05,f+.005],[x-s*.11,f+.005]],0xf6f1df)
  // These closed gates belong to the other service. Never register them
  // with the active train's leaf batches or duplicate its door numbers.
  let cursor=a
  const fixed=(lo:number,hi:number)=>{
    const n=Math.ceil((hi-lo)/1.76),l=(hi-lo)/n
    for(let j=0;j<n;j++){
      const d=lo+(j+.5)*l
      b.box('glass',d,slab,f+1.2,.024,2.10,l-.045,0x94a9b3)
      b.box('steel',d-l/2,slab,f+1.13,.12,2.26,.07,0x999d9e)
      b.box('base',d,slab,f+.09,.095,.18,l,0x838582)
      b.box('paint',d,slab,f+1.02,.032,.046,l-.05,0xc2dbe2)
    }
  }
  for(let car=0;car<10;car++)for(const offset of [-7.08,-2.36,2.36,7.08]){
    const d=st.d-90+20*car+offset
    fixed(cursor,d-.93)
    cursor=d+.93
    for(const o of [-1,1]){
      const q=slab-s*.066
      b.box('glass',d+o*.46,q,f+1.16,.028,2.13,.89,0x98b3be)
      b.box('rubber',d+o*.03,q,f+1.14,.049,2.22,.056,0x262628)
      b.box('steel',d+o*.92,slab,f+1.13,.215,2.26,.102,0xb9babb)
      b.box('paint',d+o*.46,q,f+1.02,.036,.053,.85,0xbcdadd)
    }
    b.box('light',d,slab,top+.679,.16,.055,.33,0x518262)
    if(board)b.face(board.header,d,slab-s*.129,top+.35,2.22,.37,-s*HALF)
  }
  fixed(cursor,z)
  for(const t of [-1,1]){
    const end=st.d+105*t
    for(let j=0;j<5;j++)b.box('steel',end,x-s*width/2,f+.14+j*.28,width,.045,.063,0x8d8d85)
    for(let j=0;j<=10;j++)b.box('steel',end,x-s*width*j/10,f+.665,.055,1.33,.06,0x8a8b87)
    b.box('steel',end-t*2,x,f+.64,.055,1.3,4,0x949491)
  }
}

// Metal railings flank the machine room at the end of each island.
// The northbound end has a pair of dispensers facing the passengers.
function platformEnd(b:Batch,at:number,mid:number,f:number,t:number,down:boolean){
  const d=at-t*1.65
  b.box('base',d,mid,f+1.16,3.42,2.32,2.68,down?0xc6c8ca:0x666b70)
  b.box('steel',d,mid,f+2.34,3.6,.11,2.84,0x999c9c)
  for(const u of [-1,1]){
    const q=mid+u*1.73
    if(down){
      b.box('steel',d,q,f+1.72,.06,.68,1.09,0x444749)
      for(let j=0;j<7;j++)b.box('steel',d,q+u*.032,f+1.45+j*.087,.044,.034,1.05,0x909197)
    }else{
      b.box('paint',d-t*1.35,mid+u*1.47,f+1.14,.17,2.28,.036,0xf6853b)
      const x=mid+u*.539,p=d-t*2.02
      b.box('base',d-t*1.68,x,f+.987,1.04,1.974,.67,0xb9bec2)
      b.box('rubber',p,x,f+.367,.71,.205,.032,0x353739)
      b.box('base',p,x,f+1.39,.896,.9,.042,u>0?0x634035:0x394b4b)
      b.box('light',p,x+.263,f+.771,.225,.078,.065,0xacf171)
      if(u>0)b.box('lamp',p-t*.024,x-.094,f+1.393,.478,.59,.036,0xbfddec)
      else for(let i=0;i<7;i++)for(let j=0;j<3;j++){
        b.box('paint',p-t*.031,x-.37+i*.123,f+1.142+j*.25,.086,.144,.03,[0x88c097,0x5998bd,0xe6a67e][(i+j)%3])
      }
    }
  }
}

function communication(b:Batch,d:number,x:number,s:number,f:number,labels:Signs,active:boolean){
  if(active){
    const mid=x-s*1.36,at=d+1.12
    b.box('rubber',at,mid,3.91,2.49,.756,.17,0x22272b)
    for(const k of [-1,1]){
      b.face(labels.led,at+k*.091,mid,3.91,2.38,.67,k>0?PI:0)
      b.box('steel',at,mid+k*.83,4.835,.035,1.14,.035,0x74787b)
    }
  }
  const side=x+s*.422
  b.box('paint',d,side,3.845,.491,.491,.068,0x862121)
  for(const k of [-1,1]){
    b.box('paint',d+k*.214,x,f+1.33,.286,.446,.102,0xedbd36)
    b.box('base',d+k*.271,x,f+1.294,.214,.305,.02,0x4f5761)
    if(labels.geumjeongSos)b.face(labels.geumjeongSos,d+k*.037,side,3.845,.484,.484,k>0?PI:0)
  }
}

// North and south approaches have separate bridges. The narrower one
// has a translucent barrel vault and a low band of windows under it.
function concourse(b:Batch,d:number,x:number,span:number,north:boolean){
  const r=north?2.56:12
  b.box('cement',d,x,7.15,span,.94,r*2,0x929190)
  for(const k of [-1,1]){
    const q=d+k*r
    b.box('steel',q,x,6.73,span,.24,.23,0x6e7477)
    b.box('glass',q,x,north?8.31:9.06,span,north?1.38:2.88,.081,0x69969b)
    b.box('paint',q,x,7.97,span,.28,.13,north?0x508ca6:0xb28365)
    const end=x+k*(span/2-.46)
    for(const o of [-1,1])b.box('cement',d+o*r*.8,end,3.28,.84,6.95,.84,0xb8b7b2)
    if(!north){
      // The brick south building has stepped cream window frames
      // on the street side and a blue-roofed transverse passage.
      b.box('base',q,x,10.07,span,1.26,.25,0x914f40)
      b.box('base',q,x,8.03,span,.84,.25,0xa4614c)
      b.box('base',d,end,9.02,.62,3.12,r*2,0x915848)
      for(let j=-2;j<=2;j++){
        const at=d+j*4.25,h=3.55-Math.abs(j)*.74,u=end+k*.44
        b.box('steel',at,u,7.56+h/2,.19,h,4.22,0x475763)
        b.box('paint',at,u+k*.14,7.56+h,.35,.18,4.42,0xe4e3d7)
        for(const o of [-1,1])b.box('paint',at+o*2.04,u+k*.14,7.56+h/2,.29,h,.16,0xe4e3d7)
        b.box('steel',at,u+k*.13,7.56+h/2,.12,h,.07,0xbac0bf)
      }
    }
    for(let j=-10;j<=10;j++)b.box('steel',q,x+j*span/20,north?8.31:9.06,.109,north?1.38:2.88,.153,0xb0b2ac)
  }
  if(north){
    for(let j=-6;j<6;j++){
      const angle=(j+.5)*PI/12,at=d+r*Math.sin(angle),y=9+r*Math.cos(angle)
      b.box('paint',at,x,y,span,.129,.704,0x388c83,0,-angle)
      for(let i=-10;i<=10;i++)b.box('steel',at,x+i*span/20,y,.103,.164,.708,0x939691,0,-angle)
    }
  }else{
    b.box('base',d,x,10.61,span,.34,2*r+.14,0x8f6556)
    b.box('paint',d,x,10.92,span+.48,.32,2*r+.62,0xc0c4c4)
    b.box('paint',d-b.course.dir*10,x,11.24,span+.52,.38,4.28,0x416b9d)
  }
}
function stairFlight(b:Batch,at:number,x:number,t:number,f:number,labels:Signs){
  const w=2.71
  for(let i=0;i<40;i++){
    const d=at+t*(i+.5)*.388,h=(7.62-f)*(i+1)/40
    b.box('cement',d,x,f+h/2,w,h,.39,0x868785)
    b.box('steel',d-t*.16,x,f+h,w,.016,.053,0xbec1be)
  }
  for(const u of [-1,1]){
    const q=x+u*1.38
    b.rod('steel',b.coord(at,q,f+.96),b.coord(at+t*15.52,q,8.58),.045,0xc5c6c3)
    for(let j=0;j<=10;j++){
      const d=at+t*j*1.552,y=f+(7.62-f)*j/10
      b.box('steel',d,q,y+1.43,.082,2.86,.082,0x878c90)
    }
    b.box('glass',at+t*7.76,q,(7.62+f)/2+1.43,.058,2.64,16.81,0x619b9b,0,t*.394)
  }
  b.box('base',at+t*7.76,x,(7.62+f)/2+2.86,2.93,.159,16.81,0x348677,0,t*.394)
  b.box('rubber',at-t*.19,x,f+2.54,2.79,.63,.18,0x1e3449)
  b.face(labels.exit,at-t*.29,x,f+2.54,2.65,.56,t>0?0:PI)
  b.box('bumps',at-t*.56,x,f+.019,5.63,.022,.28)
}

/** Space frame under the corrugated deck: tubes along and across the platform
 * with slanting webs up to the roof. Photographs of both islands show about
 * three cross tubes to a column bay. Spacings are estimates. */
function roofFrame(b:Batch,lo:number,hi:number,mid:number,roof:number,color:Color|number){
  const low=roof-.34,half=3.7,cell=half/2,light=0xb9b09f
  const under=(u:number)=>roof+.6*(1-Math.abs(u)/3.87)
  for(const u of [-half,-cell,0,cell,half])
    b.sweep('steel',lo,hi,[[mid+u-.045,low+.05],[mid+u-.045,low-.04],[mid+u+.045,low-.04],[mid+u+.045,low+.05]],u?light:color)
  // Thin plates stand in for the slanting tubes, which are seen from below
  // against the dark deck only.
  const web=(d:number,x:number,y:number,e:number,q:number,h:number)=>{
    const t=.032,p=b.coord(d,mid+x,y),r=b.coord(e,mid+q,h),n=b.coord(d,mid+x+(e===d?0:t*2),y+(e===d?t*2:0)),m=b.coord(e,mid+q+(e===d?0:t*2),h+(e===d?t*2:0))
    b.quad('steel',p,r,m,n,light)
  }
  const n=Math.max(1,Math.round((hi-lo)/2.67)),step=(hi-lo)/n
  for(let i=0;i<=n;i++){
    const d=lo+i*step
    b.box('steel',d,mid,low,half*2,.08,.08,light)
    for(const o of [-1,1]){
      web(d,0,low,d,o*cell/2,under(cell/2));web(d,o*cell/2,under(cell/2),d,o*cell,low)
      web(d,o*cell,low,d,o*cell*1.5,under(cell*1.5));web(d,o*cell*1.5,under(cell*1.5),d,o*half,low)
    }
    if(i<n)for(const u of [-cell,0,cell]){
      web(d,u,low,d+step/2,u,under(u));web(d+step/2,u,under(u),d+step,u,low)
    }
  }
}

export function geumjeongStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number,bench:(d:number,x:number,s:number)=>void){
  const c=b.course,a=st.d-105,z=st.d+105,roof=5.07
  const survey=stationSurvey(c.line.code,st.stop.code)
  const pitch=st.edge+width+st.edge,reach=st.side>0?0:pitch
  const local=pitch-reach,through=(gap-2*local)/3
  // Local tracks bracket two Gyeongbu through roads. Nominal spacing
  // inside the local pair is inferred from their two measured centre lines.
  const roads=[-reach,local,local+through,gap-local-through,gap-local,gap+reach]
  for(const index of st.side>0?[1,2,3,4]:[0,2,3,5])transferRoad(b,st.d,roads,index)
  // Continuous earth between the two running lines, sloping into the
  // cut on approach. The mapped yard supplies its own beds beyond.
  if(st.side<0)b.sweep('stone',st.d-259,st.d+259,[[0,-.58],[1,-.58]],0x796c5e,.5,2,undefined,undefined,false,
    at=>gapAt(c,at),0,(at,_,y)=>y-7*smoothstep(214,259,Math.abs(at-st.d)))
  b.sweep('cement',a,z,[[-reach,-1.46],[-reach,-.42],[gap+reach,-.42],[gap+reach,-1.46]],0x747475,2)
  for(const {left,right,fence:s} of aprons){
    const start=s<0?right:left,edge=start+s*width,mid=(start+edge)/2
    const active=s===st.side,toward=active?1:-1
    const down=toward*c.dir>0,main=c.line.code==='K4'?(down?4:1):(down?3:2)
    const other=down?7-main:3-main
    const facing=labels.geumjeong?.[other-1]
    for(const t of [-1,1]){
      const end=st.d+105*t
      b.box('cement',end-t*.058,mid,(f-.54)/2,width,f+.53,.114,0x93938e)
    }
    platformEnd(b,st.d+105*toward,mid,f,toward,down)
    if(down){
      b.sweep('granite',a,z,[[mid-2.76,f+.006],[mid+2.76,f+.006]],0xa7cec3,1.47)
    }
    transferDoors(b,st,labels,other,edge,s,f)
    // Corrugated canopy and open lattice visible above both PSD headers.
    for(const t of [-1,1]){
      stairFlight(b,st.d+t*43,mid,t,f,labels)
      for(const o of [-1,1])b.box('base',st.d+t*52.5,mid+o*2.7,roof,2.4,.16,21,0x54739c)
    }
    for(const [lo,hi] of [[a,st.d-63],[st.d-42,st.d+42],[st.d+63,z]]){
      b.sweep('base',lo,hi,[[mid-3.87,roof],[mid,roof+.61],[mid+3.87,roof]],0x56524d)
      b.sweep('base',lo,hi,[[mid+3.87,roof],[mid+3.87,roof+.14],[mid,roof+.75],[mid-3.87,roof+.14],[mid-3.87,roof]],0x79766f)
      roofFrame(b,lo,hi,mid,roof,survey.beam??0x958980)
      // The rows of tubes hang low, just inside the screen doors.
      for(const o of [-1,1]){
        const q=mid+o*2.95
        b.sweep('steel',lo,hi,[[q-.12,roof-.55],[q-.12,roof-.66],[q+.12,roof-.66],[q+.12,roof-.55]],0x837f76)
        b.sweep('lamp',lo,hi,[[q-.07,roof-.68],[q+.07,roof-.68]],0xe1ecf2)
      }
    }
    for(let i=-12;i<=12;i++){
      if(Math.abs(i)>=5&&Math.abs(i)<=8)continue
      const d=st.d+8*i,color=survey.beam??0x958980
      b.box('steel',d,mid,roof-.28,7.42,.107,.112,color)
      if(down)b.box('paint',d,mid,(roof+f)/2,.34,roof-f,.34,survey.postColor??0x4397b7)
      else{
        b.pole('paint',d,mid,(roof+f)/2,.187,roof-f,0x7bbdd6)
        b.pole('paint',d,mid,f+.83,.19,1.66,survey.postColor??0x4397b7)
      }
      b.box('steel',d,mid,f+.122,.416,.244,.416,0x737875)
      for(const o of [-1,1]){
        b.rod('paint',b.coord(d,mid,roof-1.01),b.coord(d,mid+o*1.55,roof-.30),.079,color,.092)
      }
      if(Math.abs(i)%6===2)communication(b,d,mid,s,f,labels,active)
      if(Math.abs(i)%3===0){
        const at=d+2.58
        for(const u of [-1,1]){
          const q=mid+u*1.54,board=labels.geumjeong?.[(u===s?other:main)-1]
          b.box('base',at,q,3.87,2.68,.54,.111,0x152b55)
          for(const k of [-1,1]){
            b.box('steel',at,q+k*.88,4.816,.034,1.352,.036,0x7a7a78)
            if(board)b.face(u*k<0?board.right:board.left,at+k*.064,q,3.87,2.65,.51,k>0?PI:0)
          }
        }
      }else if(Math.abs(i)%3===1){
        const at=d+2.98
        b.box('base',at,mid,3.93,.119,.737,3.41,0x3d4a59)
        for(const o of [-1,1])b.box('steel',at+o*1.21,mid,4.995,.054,1.41,.046,0x969a9d)
        const panel=labels.plaque
        b.face(labels.nameFor(!active),at,mid-s*.068,3.93,panel?.7*panel.width/panel.height:3.38,.704,-s*HALF)
        if(facing)b.face(facing.name,at,mid+s*.068,3.93,3.38,.704,s*HALF)
      }else if(Math.abs(i)<10)bench(d+3.45,mid,s)
    }
  }
  for(const t of [-1,1])concourse(b,st.d+t*(t*c.dir<0?61:70),gap/2,gap+2*reach+6.4,t*c.dir<0)
  supports(a,z,d=>{
    const u=(d-st.d)*c.dir
    if(Math.abs(u+61)>5&&Math.abs(u-70)>13)support(b,d,roads,-reach-2.38,gap+reach+2.38)
  })
}
