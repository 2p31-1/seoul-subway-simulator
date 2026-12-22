import {ShapeUtils,Vector2,Vector3} from 'three'
import type {Batch} from '../geometry.ts'
import type {LightMode} from '../materials.ts'

// Walls, windows and roofs for named buildings beside the line. Plans are in
// metres of the common map, heights above the local ground. A window costs
// two triangles.
export type P=[x:number,z:number]
export type Grid={
  kind:'grid';h:number;floors:number;bay:number;base:number
  /** Window size as a share of the bay and of the storey. */
  open:[number,number];wall:number;pane:number;foot?:number
}
export type Bands={kind:'bands';h:number;floors:number;base:number;wall:number;pane:number;share:number}
export type Block={plan?:P[];form?:Grid|Bands;draw?:(d:Pen,plan:P[])=>void;height:number}

export const hash=(...n:number[])=>{
  let v=17
  for(const k of n)v=Math.imul(v^Math.round(k*8),0x45d9f3b)^(v>>>15)
  return (v>>>0)/4294967296
}

export class Pen{
  b:Batch;y:number;mode:LightMode
  constructor(b:Batch,y:number,mode:LightMode){this.b=b;this.y=y;this.mode=mode}
  at(p:P,y:number){return new Vector3(p[0],this.y+y,p[1])}
  /** Corners in the order that puts the outside on the right hand. */
  turn(plan:P[]):P[]{
    let area=0
    plan.forEach((p,i)=>{const q=plan[(i+1)%plan.length];area+=p[0]*q[1]-q[0]*p[1]})
    return area>0?plan.slice().reverse():plan
  }
  wall(a:P,z:P,low:number,high:number,color:number,out=0,key='cement'){
    const l=Math.hypot(z[0]-a[0],z[1]-a[1])
    if(l<.05||high-low<.02)return
    const x=-(z[1]-a[1])/l*out,y=(z[0]-a[0])/l*out
    const p:P=[a[0]+x,a[1]+y],q:P=[z[0]+x,z[1]+y]
    this.b.quad(key,this.at(p,low),this.at(q,low),this.at(q,high),this.at(p,high),color,6)
  }
  lid(plan:P[],y:number,color:number,down=false,height?:(i:number)=>number){
    const flat=plan.map(p=>new Vector2(...p))
    for(const f of ShapeUtils.triangulateShape(flat,[])){
      let [i,j,k]=f
      const cross=(plan[j][0]-plan[i][0])*(plan[k][1]-plan[i][1])-(plan[k][0]-plan[i][0])*(plan[j][1]-plan[i][1])
      if(cross>0!==down)[j,k]=[k,j]
      const [a,b,c]=[i,j,k].map(n=>this.at(plan[n],height?height(n):y))
      this.b.quad('cement',a,b,c,c,color,6)
    }
  }
  /** A solid with a flat roof, its walls taken a little below the ground. */
  prism(plan:P[],low:number,high:number,color:number,roof=0x8d908f){
    plan.forEach((p,i)=>this.wall(p,plan[(i+1)%plan.length],low,high,color))
    this.lid(plan,high,roof)
  }
  pane(a:P,z:P,from:number,to:number,low:number,high:number,color:number,seed:number,out=.12){
    const on=(u:number):P=>[a[0]+(z[0]-a[0])*u,a[1]+(z[1]-a[1])*u]
    const lit=this.mode!=='day'&&hash(from,low,seed)<(this.mode==='night'?.34:.22)
    this.wall(on(from),on(to),low,high,lit?0xffdca6:color,out,lit?'light':'paint')
  }
}
export const length=(a:P,z:P)=>Math.hypot(z[0]-a[0],z[1]-a[1])

export function grid(d:Pen,plan:P[],g:Grid){
  d.prism(plan,-3,g.h,g.wall)
  const storey=(g.h-g.base-1.2)/g.floors
  plan.forEach((a,i)=>{
    const z=plan[(i+1)%plan.length],l=length(a,z),n=Math.floor(l/g.bay)
    if(g.foot!==undefined&&l>2)d.pane(a,z,.03,.97,.5,g.base-.7,g.foot,i)
    if(!n)return
    for(let f=0;f<g.floors;f++)for(let j=0;j<n;j++){
      const low=g.base+storey*(f+(1-g.open[1])*.6),c=(j+.5)/n,w=g.open[0]/n/2
      d.pane(a,z,c-w,c+w,low,low+storey*g.open[1],g.pane,i*31+j)
    }
  })
}
export function bands(d:Pen,plan:P[],g:Bands){
  d.prism(plan,-3,g.h,g.wall)
  const storey=(g.h-g.base-.8)/g.floors
  plan.forEach((a,i)=>{
    const z=plan[(i+1)%plan.length]
    if(length(a,z)<.6)return
    for(let f=0;f<g.floors;f++){
      const low=g.base+storey*f+storey*(1-g.share)
      // Long fronts are cut into suites, so that evening light is uneven.
      const n=Math.max(1,Math.round(length(a,z)/9))
      for(let j=0;j<n;j++)d.pane(a,z,j/n,(j+1)/n,low,low+storey*g.share,g.pane,i*31+j)
    }
  })
}
export const round=(x:number,z:number,r:number,n=14):P[]=>Array.from({length:n},(_,i)=>{
  const e=-2*Math.PI*i/n
  return [x+r*Math.cos(e),z+r*Math.sin(e)]
})
