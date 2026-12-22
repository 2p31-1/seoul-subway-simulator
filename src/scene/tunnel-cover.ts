import {smoothstep} from '../lines.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {proportions} from './way.ts'
import {vergeLand} from './verge.ts'

// Shallow bores behind their mouths, and wherever the elevation grid lies
// below the estimated rail level. Earth is banked over the roof with a slope
// down to the ground. A retaining wall holds it where a road or water leaves
// no room, and where the ground falls away the bore runs on in a concrete
// box on piers. None of this is surveyed.
const step=3,fall=1.6,widest=26,underside=-1.9
// Profiles are about as wide as what they draw, to keep the texture's scale.
const span=12,lid:ProfilePoint[]=[-1,-.5,0,.5,1].map(u=>[u*span/2,0])
const grass=0x86a48c
type Site={left:number,right:number,low:number,crest:number,width:[number,number]}
/** The outside of a bore between two distances in the same tunnel. */
export function tunnelCover(b:Batch,a:number,z:number,narrow:boolean,left:(d:number)=>number,right:(d:number)=>number){
  const c=b.course,land=vergeLand.get(c)
  if(!land?.ground)return
  const {roof,side,tubeR,cy}=proportions(c)
  const wall=(narrow?tubeR:side)+.6,lining=narrow?tubeR+cy:roof
  const level=(d:number,x:number)=>{const p=b.coord(d,x,0);return land.ground!(p.x,p.z)-c.frame(d).y}
  const free=(d:number,x:number)=>{const p=b.coord(d,x,0);return land.plantingClear(p.x,p.z,1)}
  // Everything is found at fixed distances, so neighbouring sections meet.
  const first=Math.floor(a/step),count=Math.ceil(z/step)-first
  const across=(d:number)=>{
    const l=left(d)-wall,r=right(d)+wall
    return {left:l,right:r,low:Math.min(level(d,l),level(d,(l+r)/2),level(d,r))}
  }
  const rows=Array.from({length:count+1},(_,i)=>across(Math.min(c.length,(first+i)*step)))
  // As high as the front of the portal. The ground is cut out below this.
  const top=lining+1.45
  if(rows.every(r=>r.low>=top))return
  const reach=(i:number)=>{
    const d=Math.max(0,Math.min(c.length,(first+i)*step)),r=rows[i]??across(d)
    const firm=smoothstep(-4.2,-2.4,r.low)
    return [-1,1].map(s=>{
      if(!firm)return 0
      const edge=s<0?r.left:r.right
      let q=0
      while(q<widest&&free(d,edge+s*(q+1.5)))q+=1.5
      return q*firm
    })
  }
  // Round off the line of the wall round a corner of a road.
  const room=Array.from({length:count+13},(_,i)=>reach(i-6))
  const sites:Site[]=rows.map((r,i)=>{
    const d=Math.min(c.length,(first+i)*step)
    const width=[0,1].map(k=>{
      const s=k?1:-1,edge=k?r.right:r.left
      let limit=0
      for(let j=3;j<=9;j++)limit+=Math.min(...room.slice(i+j-3,i+j+4).map(v=>v[k]))/7
      if(limit<3)return 0
      let q=0
      while(q<limit&&top-q/fall>level(d,edge+s*q))q+=1.5
      return Math.min(q,limit)
    }) as [number,number]
    // Leave only the structure under a road over the bore, or in a river.
    const mid=(r.left+r.right)/2,p=b.coord(d,mid,0)
    const bare=!free(d,mid)&&(r.low>lining||land.railPierClear?.(p.x,p.z,1)===true)
    const crest=bare?Math.max(lining+.35,Math.min(top,level(d,mid)-.1)):top
    return {...r,crest,width}
  })
  const at=(d:number)=>{
    const u=d/step-first,i=Math.max(0,Math.min(count-1,Math.floor(u)))
    return {p:sites[i],q:sites[i+1],t:u-i}
  }
  const blend=(pick:(s:Site)=>number)=>(d:number)=>{const {p,q,t}=at(d);return pick(p)*(1-t)+pick(q)*t}
  const crest=blend(s=>s.crest)
  const earth=(d:number,x:number)=>.92+.1*Math.cos(x*.41+d*.23)+.07*Math.sin(d*.11-x*.3)
  // Runs of cells which look the same.
  const runs=(test:(p:Site,q:Site)=>boolean,draw:(from:number,to:number)=>void)=>{
    for(let i=0;i<count;){
      if(!test(sites[i],sites[i+1])){i++;continue}
      let j=i+1
      while(j<count&&test(sites[j],sites[j+1]))j++
      const from=Math.max(a,(first+i)*step),to=Math.min(z,(first+j)*step)
      if(to>from+.001)draw(from,to)
      i=j
    }
  }
  const shown=(p:Site,q:Site)=>Math.min(p.low-p.crest,q.low-q.crest)<.05
  const aloft=(p:Site,q:Site)=>Math.min(p.low,q.low)<-3.2
  const l=blend(s=>s.left),r=blend(s=>s.right)
  const middle=(d:number)=>(l(d)+r(d))/2,half=(d:number)=>(r(d)-l(d))/span
  runs((p,q)=>shown(p,q)&&!aloft(p,q),(from,to)=>b.sweep('stone',from,to,lid,grass,4,step,middle,earth,false,half,0,d=>crest(d)))
  runs((p,q)=>shown(p,q)&&aloft(p,q),(from,to)=>{
    b.sweep('cement',from,to,lid,0xaeaca4,3,step,middle,undefined,false,half,0,d=>crest(d))
    b.sweep('cement',from,to,[[-span/2,underside],[span/2,underside]],0x6d6b65,3,step,middle,undefined,false,half)
    for(let k=Math.ceil(from/6);k*6<to;k++){
      const d=k*6,h=crest(d)-underside
      for(const x of [l(d),r(d)])b.box('cement',d,x,underside+h/2,.24,h+.12,.5,0xb2afa6)
    }
    for(let k=Math.ceil(from/24);k*24<to;k++){
      const d=k*24,x=middle(d),foot=level(d,x),p=b.coord(d,x,0)
      if(foot>-4.4||!land.railPierClear?.(p.x,p.z,2.2))continue
      b.box('column',d,x,(foot-1+underside-.9)/2,2.5,underside-.9-foot+1,1.7,0x969086)
      b.box('cement',d,x,underside-.5,half(d)*span-.7,1,2.1,0x969086)
    }
  })
  for(const s of [-1,1]){
    const k=s<0?0:1,edge=s<0?l:r,width=blend(o=>o.width[k])
    const shape=[0,.25,.5,.75,1].map((u):ProfilePoint=>[u*s*span,0]),scale=(d:number)=>width(d)/span
    const slope=(d:number,u:number)=>{
      const w=width(d),y=crest(d)-u*w/fall
      if(u<1)return y
      const g=level(d,edge(d)+s*w)
      return y-g<1?Math.min(y,g-.4):y
    }
    runs((p,q)=>shown(p,q)&&p.width[k]+q.width[k]>0,(from,to)=>
      b.sweep('stone',from,to,shape,grass,4,step,edge,earth,false,scale,0,(d,x)=>slope(d,x*s/span)))
    // The wall stands at the foot of the slope, or right beside the bore.
    const toe=(d:number)=>edge(d)+s*width(d)
    const foot=(d:number)=>{const g=level(d,toe(d));return g>-3.2?g-1:underside}
    runs(shown,(from,to)=>b.sweep('cement',from,to,[[0,1],[0,0]],0xbfbcb2,3,step,toe,undefined,false,undefined,0,
      (d,_,y)=>{const f=foot(d);return y?Math.max(f,slope(d,1)):f}))
    const high=(i:number)=>{const d=(first+i)*step;return slope(d,1)-level(d,toe(d))>1.2}
    const tall=new Map(sites.map((o,i)=>[o,high(i)]))
    runs((p,q)=>shown(p,q)&&tall.get(p)!&&tall.get(q)!,(from,to)=>b.sweep('cement',from,to,[[-.16,-.2],[-.16,.34],[.16,.34],[.16,-.2]],0xb9b6ab,2,step,toe,undefined,false,undefined,0,(d,_,y)=>slope(d,1)+y))
    // A wing wall closes the end of the bank beside the mouth.
    for(const [d] of c.track.zones){
      if(Math.abs(d-a)>.001&&Math.abs(d-z)>.001||width(d)<.1)continue
      for(let i=0;i<4;i++){
        const x=(u:number)=>edge(d)+s*u*width(d),u=i/4,v=(i+1)/4
        const base=(u:number)=>level(d,x(u))-1
        b.quad('cement',b.coord(d,x(u),Math.min(base(u),slope(d,u))),b.coord(d,x(v),Math.min(base(v),slope(d,v))),
          b.coord(d,x(v),slope(d,v)+.12),b.coord(d,x(u),slope(d,u)+.12),0x9f9c92,3)
      }
    }
  }
}
