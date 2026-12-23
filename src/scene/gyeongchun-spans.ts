import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {girder} from './jungang.ts'
import {waterLevel} from './riverside.ts'
import {gapAt} from './way.ts'

// Through trusses of the Gyeongchun Line, read from the front window of a
// train to Cheongnyangni (xd6NO3G6Lh8 587-589, 910-914, 1429-1431 and
// 1587-1593 s). Metres run from the named station towards Chuncheon. Lengths
// come from the running time, heights and the panel pattern from the pictures.
type Truss={code:string,from:number,to:number,panels:number,height:number,color:number,arched?:boolean}
const trusses:Truss[]=[
  {code:'P137',from:-443,to:-347,panels:8,height:9.6,color:0x4f9f6e},
  {code:'P134',from:1606,to:1690,panels:6,height:10.4,color:0x79b39c},
  {code:'P132',from:-1884,to:-1802,panels:8,height:9.8,color:0x70b6aa},
  {code:'P131',from:-895,to:-811,panels:8,height:9.8,color:0x3f9c95,arched:true},
  {code:'P131',from:-980,to:-901,panels:8,height:9.8,color:0x3f9c95,arched:true}
]

/** Between the bearings of a truss, where no pier stands. */
export function underTruss(c:Course,d:number){
  return c.line.code.startsWith('Kf')&&trusses.some(t=>{
    const st=c.stations.find(s=>s.stop.code===t.code),u=st?(d-st.d)*c.dir:NaN
    return u>t.from+3&&u<t.to-3
  })
}
export function gyeongchunSpans(b:Batch,a:number,z:number){
  const c=b.course
  if(!c.line.code.startsWith('Kf'))return
  for(const t of trusses){
    const st=c.stations.find(s=>s.stop.code===t.code)
    if(!st)continue
    const at=(m:number)=>st.d+c.dir*m,step=(t.to-t.from)/t.panels
    if(Math.max(at(t.from),at(t.to))<a||Math.min(at(t.from),at(t.to))>z)continue
    const node=(i:number)=>at(t.from+step*i)
    // The planes stand outside the masts and the railing.
    const plane=(d:number,side:number)=>gapAt(c,d)/2+side*(gapAt(c,d)/2+3.86)
    const rise=(i:number)=>{
      if(!t.arched)return t.height
      const u=2*i/t.panels-1
      return t.height*(1-.42*u**4-.06*u*u)
    }
    const p=(i:number,side:number,y:number)=>b.coord(node(i),plane(node(i),side),y)
    const dark=shade(t.color,.72)
    for(let i=0;i<t.panels;i++){
      // Each panel belongs to the section that holds its middle.
      const mid=(node(i)+node(i+1))/2
      if(mid<a||mid>=z)continue
      const first=i===0,last=i===t.panels-1
      for(const side of [-1,1]){
        b.rod('paint',p(i,side,-.55),p(i+1,side,-.55),.5,t.color,.5)
        if(first)b.rod('paint',p(0,side,-.3),p(1,side,rise(1)),.34,t.color,.62)
        else if(last)b.rod('paint',p(i,side,rise(i)),p(i+1,side,-.3),.34,t.color,.62)
        else b.rod('paint',p(i,side,rise(i)),p(i+1,side,rise(i+1)),.36,t.color,.62)
        if(!first&&!last)
          b.rod('paint',p(i,side,i%2?rise(i):-.3),p(i+1,side,i%2?-.3:rise(i+1)),.25,t.color,.46)
        if(!last)b.rod('paint',p(i+1,side,-.3),p(i+1,side,rise(i+1)),.2,i%2?t.color:dark,.4)
      }
      if(!last)b.rod('paint',p(i+1,-1,rise(i+1)),p(i+1,1,rise(i+1)),.3,t.color,.34)
      if(!first&&!last){
        const y=rise(i),q=rise(i+1)
        b.rod('paint',p(i,-1,y),p(i+1,1,q),.13,t.color,.24)
        b.rod('paint',p(i,1,y),p(i+1,-1,q),.13,t.color,.24)
      }
    }
  }
}
function shade(rgb:number,k:number){
  const f=(s:number)=>Math.round((rgb>>s&255)*k)<<s
  return f(16)|f(8)|f(0)
}

// The Bukhan crossing before Gapyeong. Its deck, railings and walls come from
// way.ts. Concrete spans of about 40 m are an estimate, seen from above only.
export function gyeongchunBridge(b:Batch,start:number,end:number){
  const c=b.course
  if(!c.line.code.startsWith('Kf'))return false
  girder(b,start,end,Math.max(1,Math.round((end-start)/40)),waterLevel(c,start,end),false)
  return true
}
