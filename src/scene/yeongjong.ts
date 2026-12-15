import * as T from 'three'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {gapAt} from './way.ts'
import {support,supports,suspension} from './catenary.ts'

// OSM 868237100, 47758090 and 227332915. The rail deck starts immediately
// beyond the Cheongna tunnel. Distances increase towards the island.
// https://www.hiway21.com/YJBridge/02_info/page5_1.jsp
// https://www.codil.or.kr/filebank/original/RK/OTKHRK500026/OTKHRK500026.pdf#page=93
// 480 m box girder, 12 x 125 m truss, suspension (125 + 300 + 125),
// 6 x 125 m truss, 1,140 m box girder. Cross sections and colours estimated.
const truss=480,channel=truss+1500,island=channel+550+750,length=island+1140
const blue=0x7896af,flange=0x4d667f,zinc=0x9ba7ac,ivory=0xd6dcd8
type Crossing={a:number,b:number,start:number}
export function yeongjongSpan(c:Course):Crossing|undefined{
  if(c.line.code!=='Ke')return
  const station=c.stations.find(s=>s.stop.name==='청라국제도시')
  if(!station)return
  const start=station.d+c.dir*1670,end=start+c.dir*length
  return {a:Math.min(start,end),b:Math.max(start,end),start}
}

function ease(t:number,a:number,z:number){
  const u=Math.max(0,Math.min(1,(t-a)/(z-a)))
  return u*u*(3-2*u)
}

// OSM 47758153/164, 47758240/248. On the island approach the north
// carriageway climbs over the railway to join the upper road to its south.
// Positions and grades are fitted to the game's rail axis.
function roads(t:number){
  const upper=-55*ease(t,3350,4370)
  const north=11.2+29*ease(t,island,3640)-74*ease(t,3640,4320)
  const south=-11.2-65*ease(t,island,4110)
  return {upper,north,south,rise:9.65*ease(t,3500,3930)}
}

const box=new T.BoxGeometry()
export function yeongjongBridge(b:Batch,a:number,z:number,span:Crossing){
  const c=b.course,dir=c.dir,mid=gapAt(c,(a+z)/2)/2
  const at=(t:number)=>span.start+dir*t
  const x=(q:number)=>mid+dir*q
  const contains=(d:number)=>d>=a&&d<z
  const beam=(u:number,q:number,y:number,v:number,r:number,h:number,w:number,color:number)=>
    b.rod('paint',b.coord(at(u),x(q),y),b.coord(at(v),x(r),h),w/2,color,w)
  // Slab and cable troughs on the railway. Running rails, ballast and
  // contact wire are emitted once by way.ts for both tracks.
  b.sweep('base',a,z,[[mid-5.3,-1.56],[mid-5.3,-.375],[mid+5.3,-.375],[mid+5.3,-1.56]],0x65676a,3)
  for(const s of [-1,1]){
    const edge=mid+s*4.78
    b.sweep('cement',a,z,[[edge-.42,-.42],[edge-.42,-.16],[edge+.42,-.16],[edge+.42,-.42]],0xa19d94)
    for(const y of [.25,.56,.87])b.sweep('steel',a,z,[[edge-.04,y],[edge-.04,y+.063],[edge+.04,y+.063],[edge+.04,y]],zinc)
  }
  supports(a,z,d=>{
    const t=(d-span.start)*dir
    if(t>3620)return support(b,d,[0,2*mid],mid-4.91,mid+4.91)
    b.box('paint',d,mid,6.96,10.65,.73,.34,flange)
    for(const s of [-1,1])suspension(b,d,mid+s*mid,s,6.61)
  })

  // Split every panel at fixed chainages. Streaming on a curve must
  // neither duplicate a leg nor change which way a diagonal slopes.
  const lo=Math.min(a*dir,z*dir)-span.start*dir
  const hi=Math.max(a*dir,z*dir)-span.start*dir
  for(const [start,end,pitch] of [[0,truss,12],[truss,island,12.5],[island,length,12]]){
    const count=(end-start)/pitch
    for(let i=Math.max(0,Math.floor((lo-start)/pitch));i<count&&start+pitch*i<=hi;i++){
      const t=start+pitch*i,d=at(t)
      if(!contains(d)&&!(dir<0&&t===0&&z===span.b))continue
      const frame=start===truss,next=t+pitch
      const centre=at(t+pitch/2)
      const surface=roads(t),far=roads(next)
      const panel=(material:string,q:number,r:number,h:number,y:number,w:number,depth:number,color:number,size=1)=>{
        const u=b.coord(d,x(q),h),v=b.coord(at(next),x(r),y)
        const axis=v.clone().sub(u),l=axis.length()
        axis.normalize()
        const cross=new T.Vector3(axis.z,0,-axis.x).normalize()
        const m=new T.Matrix4().makeBasis(cross,new T.Vector3().crossVectors(axis,cross),axis)
        m.scale(new T.Vector3(w,depth,l*size+.036)).setPosition(u.lerp(v,.5))
        b.add(box,material,m,color)
      }
      // Six upper lanes on a closed box with a median and two shoulders.
      const q=surface.upper,r=far.upper
      panel('paint',q,r,8.28,8.28,32.8,2,blue)
      panel('base',q,r,9.33,9.33,32.5,.12,0x555659)
      panel('cement',q,r,9.77,9.77,.57,.77,0xafafab)
      for(const s of [-1,1]){
        panel('cement',q+s*16,r+s*16,9.81,9.81,.48,.98,0xb5b6b5)
        for(const lane of [5.1,8.75])panel('paint',q+s*lane,r+s*lane,9.405,9.405,.15,.022,ivory,.46)
        // Lower two-lane carriageway, inner yellow line, white lane
        // markings and open guard rails. Video: k4VWtfxGfUM, 01:03–02:48.
        const l=s<0?surface.south:surface.north,k=s<0?far.south:far.north
        const y=s<0?0:surface.rise,h=s<0?0:far.rise
        panel('paint',l,k,y-.93,h-.93,10.3,1.39,flange)
        panel('base',l,k,y-.14,h-.14,10.23,.2,0x555658)
        panel('paint',l,k,y-.026,h-.026,.15,.024,ivory,.46)
        for(const side of [-1,1]){
          const curb=side*s
          const border=curb*4.15
          panel('paint',l+border,k+border,y-.026,h-.026,.14,.023,side<0?0xe9ac37:ivory)
          for(const level of [.39,.83])panel('steel',l+curb*4.82,k+curb*4.82,y+level,h+level,.17,.13,zinc)
          for(const f of [0,.333,.667]){
            b.box('steel',at(t+pitch*f),x(l+(k-l)*f+curb*4.82),y+(h-y)*f+.42,.12,1.03,.12,zinc)
            if(side===1)b.box('steel',at(t+pitch*f),x(s*4.78),.37,.068,1.08,.078,zinc)
          }
        }
        if(i%3===0){
          const pole=x(q+s*15.97)
          b.pole('steel',d,pole,13.6,.094,8.25,zinc)
          beam(t,q+s*15.97,17.66,t,q+s*13.44,18.07,.11,zinc)
          b.box('lamp',d,x(q+s*13.48),18.02,1.07,.13,.34,0xe9c888)
        }
        if(t<3620){
          panel('paint',s*5.42,s*5.42,6.96,6.96,.55,.69,flange)
          b.box('paint',d,x(s*5.4),3.03,.49,8.66,.55,blue)
          b.box('paint',d,x(s*5.4),6.43,.81,.51,.93,flange)
          b.box('base',centre,x(s*4.16),7.19,.33,.17,1.84,0x434a4f)
          b.box('lamp',centre,x(s*4.16),7.09,.28,.055,1.72,0xf1c580)
        }
        if(frame){
          const edge=s*16.9
          panel('paint',edge,edge,-1.22,-1.22,1.03,1.97,blue)
          panel('paint',edge,edge,8.27,8.27,1.13,2.31,blue)
          b.box('paint',d,x(edge),3.59,.59,9.59,.56,blue)
          beam(t,edge,i%2?7.78:-.87,next,edge,i%2?-.87:7.78,.75,blue)
          for(const v of [-.7,7.3])b.box('paint',d,x(edge),v,1.02,1.58,1.66,flange)
        }
      }
      if(t<3620)b.box('paint',d,mid,7.11,32.84,.36,.57,flange)
      if(frame)b.box('paint',d,mid,-1.99,34.65,1.32,.86,flange)
      if(frame&&t>=channel&&t<channel+550){
        // The two cables converge at the saddles on the diamond towers.
        const cable=(u:number)=>{
          const off=Math.abs(u-channel-275)
          const f=off<=150?(off/150)**2:1-(off-150)/125
          return {q:17.26-14.1*f,h:off<=150?23+40*f:9.42+53.58*f}
        }
        const p=cable(t),n=cable(next)
        for(const s of [-1,1]){
          beam(t,s*p.q,p.h,next,s*n.q,n.h,.48,ivory)
          if(t!==channel)beam(t,s*17.13,8.97,t,s*p.q,p.h,.084,zinc)
        }
      }
    }
  }
  // Piers are independent of panel ownership and the travel direction.
  const pier=(t:number,boxGirder:boolean)=>{
    const d=at(t)
    if(!contains(d)&&!(d===span.b&&z===span.b))return
    const bottom=-b.frame(d).y
    if(t===channel+125||t===channel+425){
      b.box('cement',d,mid,bottom+1.1,48.1,5.6,15.5,0x878c89)
      for(const s of [-1,1]){
        beam(t,16*s,bottom+3,t,24*s,-1.3,3.6,ivory)
        beam(t,24*s,-1.3,t,3*s,64,3.6,ivory)
        b.box('red',d,x(3*s),65.68,.45,.61,.45)
      }
      b.box('paint',d,mid,61.5,10.43,5.92,4.4,ivory)
      b.box('paint',d,mid,-2.21,48.5,2.33,4.39,ivory)
      return
    }
    if(boxGirder){
      const {north,south,upper,rise}=roads(t)
      for(const [q,w,h] of [[0,11,-1.56],[north,10.3,rise-1.62],[south,10.3,-1.62]]){
        // The last ramp crosses the tracks on a portal. A column under
        // its centreline would stand between the two running rails.
        if(h>0&&Math.abs(q)<8){
          b.box('paint',d,mid,h-.43,16.4,.88,2.38,blue)
          for(const s of [-1,1])b.box('column',d,x(s*7.17),(h-.85+bottom)/2,1.61,h-.85-bottom,2.25,0x919597)
          continue
        }
        b.box('paint',d,x(q),h-.76,w,1.53,1.76,blue)
        b.box('column',d,x(q),(h-1.5+bottom)/2,2.83,h-1.5-bottom,2.61,0x919597)
      }
      // On the island the upper expressway bends away from the railway.
      if(t>=island+300){
        b.box('paint',d,x(upper),6.54,32.8,1.51,2.3,blue)
        for(const s of [-1,1]){
          const q=upper+s*13.45
          const top=Math.abs(q)<7?-1.52:5.81
          if(top<0)continue
          b.box('column',d,x(q),(top+bottom)/2,1.82,top-bottom,1.94,0x868d8e)
        }
      }
    }else{
      b.box('paint',d,mid,-3.26,34.7,1.33,3.51,flange)
      b.box('cement',d,mid,-4.89,34.32,1.96,5.74,0x9b9993)
      b.box('column',d,mid,(bottom-5.72)/2,15.32,-5.72-bottom,5.47,0x969997)
      b.box('cement',d,mid,bottom+.1,19,3.63,9.4,0x717576)
    }
  }
  for(let i=0;i<8;i++)pier(i*60,true)
  for(let i=0;i<=12;i++)pier(truss+125*i,false)
  pier(channel+125,false)
  pier(channel+425,false)
  for(let i=0;i<=6;i++)pier(channel+550+i*125,false)
  for(let i=1;i<=19;i++)pier(island+i*60,true)
}
