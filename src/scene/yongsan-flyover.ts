import {BoxGeometry,IcosahedronGeometry,Matrix4,Vector3} from 'three'
import {smoothstep} from '../lines.ts'
import {random,type Batch} from './geometry.ts'
import {hanLayout,hanSiding} from './han.ts'
import {crossSection,onRoad,roadAxes} from './wayside.ts'
import {yongsanTracks,type YongsanPoint,type YongsanTrack} from './yongsan-tracks.ts'

// Yongsan Bridge, OSM 308993307/311 and 380059536/578. The upper
// tracks cross the lower yard at a shallow angle. The two openings over
// Line 1 have ribbed green plate girders and deep concrete wall piers.
// Colours, number of intermediate spans and sizes estimated from
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=4077s and Esri imagery.
const steel=0x44695d,flange=0x36574d,cement=0xbab9b0,iron=0x757878
const unit=new BoxGeometry(),leaves=new IcosahedronGeometry(.5)
type Junction=NonNullable<ReturnType<typeof yongsanTracks>>
type Part={b:Batch,lo:number,hi:number}

const offset=(p:YongsanPoint,x:number,h:number)=>new Vector3(p.x-p.dz*x,p.y+h,p.z+p.dx*x)
function block(b:Batch,p:YongsanPoint,key:string,x:number,h:number,w:number,rise:number,len:number,color:number){
  b.block(key,p.x-p.dz*x,p.y+h,p.z+p.dx*x,w,rise,len,color,p.yaw)
}

// All long pieces share a chord and grade. Adjacent batches may cut
// through a span, but always use the same XYZ at their common boundary.
function chord(b:Batch,a:YongsanPoint,z:YongsanPoint){
  const dx=z.x-a.x,dy=z.y-a.y,dz=z.z-a.z
  const len=Math.hypot(dx,dy,dz)
  const rot=new Matrix4().makeRotationY(Math.atan2(-dx,-dz))
    .multiply(new Matrix4().makeRotationX(Math.asin(dy/len)))
  const scale=new Vector3()
  return (key:string,x:number,h:number,w:number,rise:number,color:number)=>{
    const m=rot.clone().scale(scale.set(w,rise,len+.045))
    m.setPosition((a.x+z.x)/2+rot.elements[0]*x,(a.y+z.y)/2+h,(a.z+z.z)/2+rot.elements[2]*x)
    b.add(unit,key,m,color)
  }
}

// The station fan in Line 1 is centred on the chosen running pair. Join
// its easternmost two faces exactly at the split in way.ts. Keep the
// original survey alignment all the way to the last possible KTX car.
function approaches({b,hi}:Part,hub:Junction){
  const c=b.course,station=c.track.han
  if(hi<=-310)return hub
  const approach=(r:YongsanTrack,index:number)=>{
    if(!station)return r
    const end=-180,d=station.yongsan+c.dir*end,f=c.frame(d),p=r.point(end)
    const roads=[...hanLayout(c,d)!.positions,...hanSiding(c,d).slice(0,-2)]
    const x=roads.sort((a,b)=>(a-b)*c.dir)[index]*c.layoutSign(d)
    const ox=f.x-f.dz*x-p.x,oz=f.z+f.dx*x-p.z,oy=f.y-p.y
    return {...r,end,point(s:number){
      if(s<=-310)return r.point(s)
      const q=r.point(s),t=smoothstep(-310,end,s)
      const derivative=6*(s+310)*(end-s)/130**3
      const u=q.dx+derivative*ox,v=q.dz+derivative*oz,len=Math.hypot(u,v)
      return {...q,x:q.x+t*ox,z:q.z+t*oz,y:q.y+t*oy,dx:u/len,dz:v/len,yaw:Math.atan2(-u,-v)}
    }}
  }
  const down=approach(hub.down,0),up=approach(hub.up,1)
  // At the ladder the connector crosses the down road and then merges
  // with the up road. Its final turnout is scenery only.
  const rail=hub.ktx,p=rail.point(rail.end)
  const ktx={...rail,end:-193,point(s:number){
    if(s<=-310)return rail.point(s)
    const q=rail.point(s),extra=s-q.s,original=hub.up.point(s),target=up.point(s)
    const t=smoothstep(rail.end,-193,s)
    return {...target,s,x:target.x+(q.x+p.dx*extra-original.x)*(1-t),
      z:target.z+(q.z+p.dz*extra-original.z)*(1-t),y:target.y}
  }}
  return {down,up,ktx}
}

// The Seoul express runs beside these tracks, down to four metres away and
// up to two metres lower. Width of the deck on one side which leaves it room.
function deckReach(b:Batch,p:YongsanPoint,s:number,k:number){
  const c=b.course,han=c.track.han
  if(!han)return 2.9
  const near=han.yongsan+c.dir*s
  const {d,q}=crossSection(c,p.x,p.z,near),edge=crossSection(c,p.x-p.dz*k,p.z+p.dx*k,near).q
  let reach=2.9
  for(const a of roadAxes(c,d)){
    const apart=(a-q)*Math.sign(edge-q)
    // A road which is any closer is about to join this one, at its level.
    if(apart>3.2)reach=Math.min(reach,apart-1.75)
  }
  return reach
}

function tracks(part:Part,r:YongsanTrack,side:number,active:boolean,branch=false){
  const {b,lo,hi}=part
  const start=Math.max(lo,r.start),end=Math.min(hi,r.end)
  if(end-start<.001)return
  const upper=side!==0,han=b.course.track.han
  // The skewed southern abutment clears the Line 1 down road last on
  // the west edge. Split at the bearing line, not at a batch midpoint.
  const bearing=r.bridgeEnd+(branch?2:5)
  const steps=[start,end],step=upper?5:7
  for(let d=Math.ceil(start/step)*step;d<end;d+=step)if(d>start)steps.push(d)
  if(upper)for(const d of [r.bridgeStart,bearing])if(d>start&&d<end)steps.push(d)
  steps.sort((u,v)=>u-v)
  for(let j=1;j<steps.length;j++){
    const a=steps[j-1],z=steps[j]
    if(z-a<.001)continue
    const m=(a+z)/2,p=r.point(m)
    const bar=chord(b,r.point(a),r.point(z))
    const bridge=upper&&m>=r.bridgeStart&&m<bearing
    const single=branch&&side===-1&&m< -777
    const edge=branch?(side<0?m< -306:m< -418):(side>0||m< -418||m> -268)
    if(!active){
      bar('stone',0,-.45,3.9,.36,upper?0xb0a495:0x877966)
      for(const sign of [-1,1]){
        bar('base',sign*.751,-.115,.114,.16,0x684941)
        bar('steel',sign*.751,-.019,.078,.042,0xb2b4ad)
      }
      bar('base',0,5.19,.03,.028,0x574b39)
      bar('base',0,6.02,.03,.028,0x4b4335)
      block(b,p,'steel',0,5.61,.021,.85,.021,0x554839)
    }
    if(!upper){
      bar('stone',0,-2.93,4.55,4.64,0x827965)
      continue
    }
    const left=deckReach(b,p,m,-1),right=deckReach(b,p,m,1)
    const mid=(right-left)/2,width=left+right
    bar('base',mid,-.74,width,.46,0x98988e)
    if(bridge){
      bar('base',0,-1.04,5.45,.26,0x565853)
      for(const k of [-1,1]){
        bar('paint',k*1.94,-1.88,.23,1.73,steel)
        bar('paint',k*1.94,-2.71,.72,.16,flange)
      }
      block(b,p,'paint',0,-1.76,4.04,1.18,.19,0x38574f)
    }else{
      // Retaining walls follow the rising tracks from the turnout and
      // the Hyochang tunnel. Only the crossing itself is open underneath.
      const depth=Math.max(2,p.y-14)
      bar('cement',mid,-.92-depth/2,width-.46,depth,cement)
      block(b,p,'base',mid,-.9-depth/2,width-.3,depth,.24,0x999b96)
    }
    for(const k of single?[-1,1]:edge?[side]:[]){
      if(han&&[a,m,z].some(s=>{
        const p=r.point(s),x=k*2.76
        return onRoad(b.course,p.x-p.dz*x,p.z+p.dx*x,han.yongsan+b.course.dir*s)
      }))continue
      bar('base',k*2.73,-.41,.46,.65,cement)
      bar('base',k*2.76,-.07,.52,.11,0x979a90)
      for(const h of [.28,.65,1.04])bar('steel',k*2.78,h,.062,.058,iron)
      for(const d of [a,(a+z)/2]){
        const post=r.point(d)
        block(b,post,'base',k*2.78,.49,.083,1.18,.09,iron)
        if(bridge){
          block(b,post,'paint',k*2.1,-1.89,.34,1.53,.125,0x628779)
          block(b,post,'steel',k*2.64,-.73,.17,.14,.22,0x575751)
        }
      }
    }
  }
  if(!active){
    const pitch=upper?.676:.81
    for(let i=Math.ceil(start/pitch);i*pitch<end;i++){
      const s=i*pitch
      // Once the rails overlap at a turnout, expose a single set of ties.
      if(branch&&(side>0?s< -756||s> -356:s> -289&&s< -272||s> -212))continue
      block(b,r.point(s),'base',0,branch?-.225:-.211,2.37,.123,.238,0x918a7d)
    }
  }
}

// Portal frames have the same contact height as the lower wires. The
// heads on the two pairs are independent until their approaches converge.
function portals(part:Part,r:YongsanTrack,from:number,to:number,pair?:YongsanTrack,ground=false){
  const {b,lo,hi}=part
  const spacing=ground?42:33
  for(let s=from;s<to;s+=spacing){
    if(s<lo||s>=hi||ground&&s> -651&&s< -474)continue
    const p=r.point(s)
    // The two OSM polylines have different lengths. Project onto the
    // other centreline rather than imposing a constant track spacing.
    let width=0
    if(pair){
      const q=pair.point(s)
      const other=pair.point(s-(q.x-p.x)*p.dx-(q.z-p.z)*p.dz)
      width=(other.z-p.z)*p.dx-(other.x-p.x)*p.dz
    }
    const place=(x:number,h:number,w:number,height:number,l:number,c=iron)=>
      block(b,p,'base',x,h,w,height,l,c)
    const han=b.course.track.han
    for(const x of [-2.57,width+2.57]){
      // The Seoul express runs close to this approach. Hang the frame from
      // the other leg where one would stand on its track.
      if(han&&onRoad(b.course,p.x-p.dz*x,p.z+p.dx*x,han.yongsan+b.course.dir*s))continue
      place(x,3.48,.23,7.72,.23,0x808582)
      place(x,.12,.48,.54,.48,cement)
      place(x,7.28,.28,.16,.28,flange)
      for(const y of [2.12,5.43,6.19])place(x,y,.273,.081,.274,0x485051)
    }
    for(const y of [6.61,7.12])place(width/2,y,width+5.28,.09,.18)
    const n=pair?10:6
    for(let j=0;j<n;j++){
      const x=-2.57+j*(width+5.14)/n
      b.rod('steel',offset(p,x,j%2?7.12:6.61),offset(p,x+(width+5.14)/n,j%2?6.61:7.12),.028,iron,.058)
    }
    for(const x of pair?[0,width]:[0]){
      place(x,6.31,.048,.64,.048)
      const k=x>0?1:-1
      for(let j=0;j<4;j++)place(x,6.26+j*.075,.21,.046,.21,0x574535)
      place(x+k*.51,5.26,1.06,.07,.07)
      b.rod('steel',offset(p,x+k,5.27),offset(p,x+k*2.53,6.21),.045,iron)
    }
  }
}

function supports({b,lo,hi}:Part,hub:Junction){
  // The abutments and the walls dividing spans are parallel to the
  // tracks BELOW. A normal pier across either upper pair would foul them.
  for(const [s,x,length,top] of [
    [-640,48,16,29.94],[-609,55,18,29.72],
    [-596,24,19,30.69],[-571,24,20,30.68],
    [-571,7.76,20,30.77],[-541,7.76,22,30.69],
    [-553,-4.2,20,30.63],[-524,-4.2,22,30.53]
  ]){
    if(s<lo||s>=hi)continue
    const p=hub.oneDown.point(s),h=top-p.y
    block(b,p,'cement',x,(h-6)/2,1.16,h+6,length,0xb5b1a6)
    block(b,p,'base',x,h-.51,1.54,.92,length+.23,0x9d9c93)
    block(b,p,'base',x,h-.12,1.67,.24,length+.29,0xd0cec3)
    for(let j=-length/2+1;j<length/2;j+=2.75){
      const q=hub.oneDown.point(s+j)
      block(b,q,'cement',x,(h-2)/2,1.44,h,.62,0xaba99e)
      block(b,q,'base',x,h-1.17,1.59,.62,.75,0x999990)
    }
  }
  // Short straight bays at the northern end of the Yongsan Line deck.
  for(const s of [-735,-709,-682,-655,-628]){
    if(s<lo||s>=hi)continue
    const p=hub.down.point(s),height=p.y-16
    block(b,p,'cement',2.12,-2.96,9.76,1.37,1.78,cement)
    for(const x of [-.78,5.02]){
      block(b,p,'cement',x,-3.38-height/2,1.42,height,1.62,0xb8b8ac)
      block(b,p,'base',x,-3.96,2.04,.89,1.74,0x999c8e)
    }
  }
}

// Cable drums beside the northbound view and ivy on the outside of the
// east retaining wall. Dimensions and positions estimated from the cab.
function equipment({b,lo,hi}:Part,hub:Junction){
  for(const s of [-483,-480.9,-478.8]){
    if(s<lo||s>=hi)continue
    const p=hub.oneDown.point(s)
    const at=(x:number)=>offset(p,x,.19)
    block(b,p,'cement',-7.75,-.86,2.24,.43,2.13,0x918d81)
    b.rod('base',at(-8.36),at(-7.14),.71,0x385990)
    for(const x of [-8.4,-7.1]){
      b.rod('paint',at(x-.06),at(x+.06),.85,0xc8a12a)
      b.rod('base',at(x-.09),at(x+.09),.22,0xa37e2b)
      b.rod('base',at(x-.10),at(x+.10),.091,0x574b37)
    }
  }
  for(const s of [-488,-471,-443,-414,-392,-364]){
    if(s<lo||s>=hi)continue
    const roll=random(-s*137),spread=2+roll()*4
    for(let j=-spread;j<=spread;j+=.49){
      const p=hub.up.point(s+j)
      const depth=(p.y-24)*(.21+.73*roll())*(1-.53*Math.abs(j)/spread)
      for(let k=0;k<depth;k+=.72){
        const q=hub.up.point(s+j+roll()*.4)
        const centre=offset(q,2.66+roll()*.07,-.96-k-roll()*.36)
        const shape=new Matrix4().makeRotationY(q.yaw+roll()*.5)
        shape.scale(new Vector3(.37+roll()*.39,1.08+roll()*.64,.64+roll()*.48))
        b.add(leaves,'base',shape.setPosition(centre),
          [0x4e613b,0x415333,0x626e3c,0x617646][Math.floor(4*roll())])
      }
    }
  }
}

export function yongsanFlyover(b:Batch,a:number,z:number){
  const c=b.course,hub=yongsanTracks(c)
  if(!hub||a>=hub.to||z<=hub.from)return
  const lo=((c.dir>0?a:z)-hub.yongsan)*c.dir,hi=lo+z-a
  const part={b,lo,hi},commuter=c.line.code==='Kc'
  if(lo>=(commuter?-140:-180)||hi<=hub.ktx.start)return
  const {down,up,ktx}=approaches(part,hub)
  tracks(part,down,-1,commuter)
  tracks(part,up,1,commuter)
  tracks(part,ktx,-1,false,true)
  tracks(part,hub.spur,1,false,true)
  if(commuter){
    tracks(part,hub.oneDown,0,false)
    tracks(part,hub.oneUp,0,false)
    portals(part,hub.oneDown,-1279,-160,hub.oneUp,true)
  }
  portals(part,hub.down,-951,-426,hub.up)
  portals(part,hub.ktx,-1820,-772)
  portals(part,hub.ktx,-723,-425,hub.spur)
  portals(part,ktx,-393,-284,up)
  portals(part,down,-261,-209,up)
  supports(part,hub)
  equipment(part,hub)
}
