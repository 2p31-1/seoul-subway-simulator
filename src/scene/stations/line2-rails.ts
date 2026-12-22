import type {Batch} from '../geometry.ts'

// Upright bars under a flat handrail, the pattern on both Line 2 river
// bridges. The river shows between the bars, as in the window views
// linked in docs/seoul-line2-trackside.md. Pitch and height are estimates
// against the sleepers. Bars are single quads: at speed only their rhythm
// is visible.
export type Pickets={from:number,to:number,pitch:number,width:number,color:number,post?:number}
export const dangsanRail:Pickets={from:.06,to:.98,pitch:.2,width:.055,color:0xb7aa93,post:2.4}
export const jamsilRail:Pickets={from:-.3,to:.78,pitch:.24,width:.07,color:0xe4e6e3,post:2.4}
export const jamsilOuter:Pickets={from:.74,to:1.72,pitch:.24,width:.07,color:0xe4e6e3,post:3}

export function pickets(b:Batch,a:number,z:number,x:number,{from,to,pitch,width,color,post}:Pickets){
  const each=(pitch:number,draw:(d:number)=>void)=>{
    for(let i=Math.ceil(a/pitch);i*pitch<z;i++)draw(i*pitch)
  }
  for(const [y,h,w] of [[to,.07,.13],[from+.04,.05,.06]])
    b.sweep('paint',a,z,[[x-w/2,y-h/2,.6],[x-w/2,y+h/2,.9],[x+w/2,y+h/2,1.05],[x+w/2,y-h/2,.6],[x-w/2,y-h/2,.5]],color,1,3)
  each(pitch,d=>{
    const e=d+width
    b.quad('paint',b.coord(d,x,from),b.coord(e,x,from),b.coord(e,x,to),b.coord(d,x,to),color)
  })
  if(post)each(post,d=>b.box('paint',d,x,(from+to)/2,.07,to-from,.07,color))
}
