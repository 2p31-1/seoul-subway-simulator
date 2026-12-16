// Namtaeryeong (434) to Seonbawi (435): the Seoul Metro right-hand
// double track becomes Korail's left-hand double track by grade separation.
// Only the native Metal build consumes this module. The web keeps its
// layoutSign swap and isTube treatment around changeAt.
//
// Evidence (docs/photo-audit/k4-namtaeryeong-twist.md):
//  - Plan: the two OSM running lines in public/data/seoul.json leave
//    Namtaeryeong apart, separate by up to ~92 m and cross once in plan.
//    The crossing point is computed from that data, not assumed.
//  - Sequence, double track > two single-track bores > one grade-separated
//    crossing > double track: mediahub.seoul.go.kr/archives/140817 (high).
//  - Southbound (to Oido) upper, northbound (to Seoul) lower: medium
//    confidence (m.blog.naver.com/overroad89/90161448244 photo 10 and
//    m.cafe.daum.net/kicha/ANn/9464 agree).
//  - The chamber length, nose spacing, depth of the dip and its ramps are
//    ESTIMATES chosen for clearance and the 30 per mille cap of line 4.
//    No surveyed level or crossing chainage has been found.
import {smoothstep} from '../lines.ts'
import type {Course} from '../course.ts'
import {gapAt} from '../scene/way.ts'

/** Estimated dimensions (m). Keep CHAMBER a multiple of 20 so the chamber
 * ends fall on both the 4 m native sample grid and the 5 m scenery grid. */
export const TWIST_ESTIMATE={
  /** Bifurcation chamber where the two roads separate inside a wide box. */
  chamber:100,
  /** Track centre spacing at the pillar nose: two 6.18 m bores and a 1 m pillar. */
  nose:7.2,
  /** Rail-to-rail drop of the lower (northbound) bore at the crossing.
   * Upper bore interior 7.7 m to the crown, lining and cover ~1.3 m. */
  dip:9,
  /** Flat bottom either side of the crossing (crossing angle ~23 degrees). */
  flat:30,
  /** Preferred smoothstep ramp, giving at most 1.5*9/560 = 24 per mille. */
  ramp:560,
}

export type Twist={
  /** Chainage of this course, increasing in its direction of travel. */
  split:number,nose:number,cross:number,tail:number,merge:number,
  /** Ramp length used for this course (0 on the upper bore). */
  ramp:number,flat:number,dip:number,upper:boolean,
  /** World position of the plan crossing, from the two OSM lines. */
  point:[x:number,z:number],
}

const grid=(d:number,up:boolean)=>(up?Math.ceil(d/20):Math.floor(d/20))*20
const near=(c:Course,code:string)=>c.stations.find(s=>s.stop.code===code)

/** Signed lateral position of `other`'s nearest point, right of `c` at d. */
function lateral(c:Course,other:Course,d:number,lo:number,hi:number){
  const p=c.frame(d)
  let best=Infinity,lat=0,at=lo
  for(let e=lo;e<=hi;e+=2){
    const q=other.frame(e),h=(q.x-p.x)**2+(q.z-p.z)**2
    if(h<best){best=h;lat=(q.x-p.x)*-p.dz+(q.z-p.z)*p.dx;at=e}
  }
  return {lat,at,p}
}

/** Both K4 directions must be supplied: `other` is the opposite running line. */
export function namtaeryeongTwist(c:Course,other:Course):Twist|undefined{
  if(c.line.code!=='K4')return
  const [a,b]=[near(c,'434'),near(c,'435')]
  const [u,v]=[near(other,'434'),near(other,'435')]
  if(!a||!b||!u||!v)return
  const [first,last]=a.d<b.d?[a,b]:[b,a]
  const [lo,hi]=[Math.min(u.d,v.d),Math.max(u.d,v.d)]
  // Start the chamber only once the platform taper has returned to the
  // open-line spacing, so the station construction is unchanged.
  const open=gapAt(c,(first.d+last.d)/2)
  let s=first.d+first.half
  while(Math.abs(gapAt(c,s)-open)>.01&&s<last.d)s+=4
  let e=last.d-last.half
  while(Math.abs(gapAt(c,e)-open)>.01&&e>first.d)e-=4
  const split=grid(s+20,true),merge=grid(e-20,false)
  const nose=split+TWIST_ESTIMATE.chamber,tail=merge-TWIST_ESTIMATE.chamber
  // The one plan crossing of the two OSM running lines.
  let prev=lateral(c,other,nose,lo,hi),cross:number|undefined,point:[number,number]=[0,0]
  for(let d=nose+4;d<=tail;d+=4){
    const next=lateral(c,other,d,lo,hi)
    if(Math.sign(next.lat)!==Math.sign(prev.lat)){
      const t=prev.lat/(prev.lat-next.lat)
      cross=d-4+4*t
      const p=c.frame(cross)
      point=[p.x,p.z]
      break
    }
    prev=next
  }
  if(cross===undefined)return
  // Southbound (Namtaeryeong to Seonbawi) runs in the upper bore.
  const upper=a.d<b.d
  const {flat,ramp:preferred,dip}=TWIST_ESTIMATE
  const ramp=upper?0:Math.min(preferred,cross-flat-nose-20,tail-cross-flat-20)
  return {split,nose,cross,tail,merge,ramp,flat,dip:upper?0:dip,upper,point}
}

/** Vertical offset of the rail (m), 0 outside the lower bore's dip. */
export function twistDip(t:Twist,d:number){
  if(t.upper||!t.ramp)return 0
  const u=Math.abs(d-t.cross)-t.flat
  return -t.dip*(1-smoothstep(0,t.ramp,u))
}
/** Slope of twistDip (m/m). */
export function twistSlope(t:Twist,d:number){
  const h=.5
  return (twistDip(t,d+h)-twistDip(t,d-h))/(2*h)
}
/** Track spacing: widening chamber, then a single bore (0) between noses. */
export function twistGap(t:Twist,d:number,base:number){
  if(d<t.split||d>t.merge)return base
  if(d<=t.nose)return base+(TWIST_ESTIMATE.nose-base)*smoothstep(t.split,t.nose,d)
  if(d>=t.tail)return base+(TWIST_ESTIMATE.nose-base)*(1-smoothstep(t.tail,t.merge,d))
  return 0
}
