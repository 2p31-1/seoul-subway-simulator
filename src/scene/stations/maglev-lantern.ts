import {MeshBasicMaterial} from 'three'
import {daylight} from '../airport-stations.ts'
import type {Shade} from '../geometry.ts'
import type {Shed} from './arex-parts.ts'
import {bar,panel,type Spot} from './arex-hall-parts.ts'

/**
 * The oval lantern of Paradise City and Water Park. It breaks through the
 * closed deck above the tracks and rises as a shallow dome of milky panes in
 * a white grid. The frames of the roof run on beneath it: photos 465, 18430,
 * 8823 and 43214.
 *
 * `hole` is the opening left in the deck, from t to t and half as wide as x.
 * `low` and `high` give the soffit and the weather skin at a lateral offset.
 */
export function ovalLantern(s:Shed,q:(x:number)=>number,hole:{from:number;to:number;x:number},low:(x:number)=>number,high:(x:number)=>number,soffit:Shade,deck:number){
  if(!s.b.kit.has(daylight))s.b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
  const mid=(hole.from+hole.to)/2,half=(hole.to-hole.from)/2
  const long=half-1.1,wide=hole.x-.5,sides=32,crown=1.15
  const white=0xe4e6e4,milk=0xf2f4ee
  const oval=(i:number,k:number)=>{
    const e=i/sides*Math.PI*2
    return [mid+long*k*Math.cos(e),wide*k*Math.sin(e)] as const
  }
  // The corners of the opening fall on the diagonals of the oval. The ring
  // reaches a little under the deck, as their edges are divided differently.
  const lap=.12,sink=.03
  const edge=(i:number)=>{
    const e=i/sides*Math.PI*2,k=1/Math.max(Math.abs(Math.cos(e)),Math.abs(Math.sin(e)))
    return [mid+(half+lap)*k*Math.cos(e),(hole.x+lap)*k*Math.sin(e)] as const
  }
  const put=([t,x]:readonly [number,number],y:number):Spot=>[t,q(x),y]
  const dome=(t:number,x:number)=>high(0)+.1+crown*(1-((t-mid)/long)**2-(x/wide)**2)
  const skin=(i:number,k:number,lift:number)=>{
    const [t,x]=oval(i,k)
    return put([t,x],dome(t,x)+lift)
  }
  for(let i=0;i<sides;i++){
    const a=oval(i,1),z=oval(i+1,1),c=edge(i),d=edge(i+1)
    panel(s,'paint',put(a,low(a[1])),put(z,low(z[1])),put(d,low(d[1])+sink),put(c,low(c[1])+sink),soffit)
    panel(s,'base',put(a,high(a[1])),put(z,high(z[1])),put(d,high(d[1])-sink),put(c,high(c[1])-sink),deck)
    panel(s,'paint',put(a,low(a[1])),put(z,low(z[1])),skin(i+1,1,0),skin(i,1,0),white)
    bar(s,put(a,low(a[1])-.06),put(z,low(z[1])-.06),.09,white)
    const rings=[1,.72,.4,0]
    for(let j=0;j<3;j++){
      const k=rings[j],n=rings[j+1]
      panel(s,'glass',skin(i,k,.08),skin(i+1,k,.08),skin(i+1,n,.08),skin(i,n,.08),0x67a9d6)
      // The panes shine on one side only, so they are wound to face down.
      const p=skin(i,k,0),q=skin(i+1,k,0),r=skin(i+1,n,0),o=skin(i,n,0)
      if(s.b.course.dir<0)panel(s,daylight,p,q,r,o,milk)
      else panel(s,daylight,q,p,o,r,milk)
    }
  }
  // Bars of the grid follow the dome a hand below the panes.
  const rib=(from:readonly [number,number],to:readonly [number,number],parts:number,r:number)=>{
    const at=(i:number):Spot=>{
      const u=i/parts,t=from[0]+(to[0]-from[0])*u,x=from[1]+(to[1]-from[1])*u
      return put([t,x],dome(t,x)-.05)
    }
    for(let i=0;i<parts;i++)bar(s,at(i),at(i+1),r,white)
  }
  for(let t=-Math.floor(long/1.3)*1.3;t<long;t+=1.3){
    const x=wide*Math.sqrt(1-(t/long)**2)-.12
    if(x>.5)rib([mid+t,-x],[mid+t,x],4,.05)
  }
  for(let x=-3.9;x<4;x+=1.3){
    const t=long*Math.sqrt(1-(x/wide)**2)-.12
    rib([mid-t,x],[mid+t,x],8,.035)
  }
}
