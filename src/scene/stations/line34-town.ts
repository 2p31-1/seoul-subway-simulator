import type {Vector3} from 'three'
import {Pen,round,type Block,type P} from './town-parts.ts'

// Landmarks a few steps from the exits of Lines 3 and 4. Places and outlines
// of the first two follow the common footprints. Shapes are read from the
// photographs named below, heights and the smaller sizes are estimates.
const stone=0xa9a399,pale=0xbab4a8,tiles=0x43484b,timber=0x55302a,green=0x3f5f52,plaster=0xcdcac2

/** Local axes: u along the width, v to the side that faces outwards. */
const axes=(x:number,z:number,yaw:number)=>(u:number,v:number):P=>
  [x+Math.cos(yaw)*u+Math.sin(yaw)*v,z-Math.sin(yaw)*u+Math.cos(yaw)*v]
type At=(u:number,v:number)=>P
const box=(d:Pen,at:At,u:number,v:number,w:number,l:number,low:number,high:number,color:number,roof=color)=>
  d.prism(d.turn([at(u-w/2,v-l/2),at(u+w/2,v-l/2),at(u+w/2,v+l/2),at(u-w/2,v+l/2)]),low,high,color,roof)

/** Tiled roof whose slopes sag and whose corners turn up. */
function hip(d:Pen,at:At,cv:number,half:readonly [number,number],eave:number,rise:number,top:number){
  const [U,V]=half,n=20,m=10
  const y=(u:number,v:number)=>{
    const t=Math.min(1,Math.min((U-Math.abs(u))/(V*1.05),(V-Math.abs(v))/V)/top)
    return eave+rise*t**1.4+1.1*(Math.abs(u)/U)**6*(Math.abs(v)/V)**4
  }
  const p=(i:number,j:number,drop=0):Vector3=>{
    const u=U*(2*i/n-1),v=V*(2*j/m-1)
    return d.at(at(u,cv+v),drop?eave-.35+(y(u,v)-eave)*.25:y(u,v))
  }
  for(let i=0;i<n;i++)for(let j=0;j<m;j++){
    d.b.quad('base',p(i,j),p(i+1,j),p(i+1,j+1),p(i,j+1),tiles,2)
    // Painted rafters below the overhang.
    if(i<3||i>=n-3||j<2||j>=m-2)d.b.quad('paint',p(i,j,1),p(i+1,j,1),p(i+1,j+1,1),p(i,j+1,1),green)
  }
  for(const j of [0,m])for(let i=0;i<n;i++)d.b.quad('paint',p(i,j),p(i+1,j),p(i+1,j,1),p(i,j,1),0x6d706e)
  for(const i of [0,n])for(let j=0;j<m;j++)d.b.quad('paint',p(i,j),p(i,j+1),p(i,j+1,1),p(i,j,1),0x6d706e)
}
/** Dark timber storey: red columns, brackets and shutters. */
function storey(d:Pen,at:At,cv:number,w:number,l:number,low:number,high:number,bays:number){
  box(d,at,0,cv,w-.5,l-.5,low,high,0x3a2a26)
  const beam=high-.9
  for(const s of [-1,1]){
    const a=at(-w/2,cv+s*l/2),z=at(w/2,cv+s*l/2)
    for(const [p,q] of [[a,z],[z,a]] as const)d.wall(p,q,beam,high,green,.02,'paint')
    for(let i=0;i<=bays;i++)box(d,at,(i/bays-.5)*w,cv+s*l/2,.55,.55,low,beam+.2,timber)
  }
  for(const s of [-1,1]){
    const a=at(s*w/2,cv-l/2),z=at(s*w/2,cv+l/2)
    for(const [p,q] of [[a,z],[z,a]] as const)d.wall(p,q,beam,high,green,.02,'paint')
    box(d,at,s*w/2,cv,.55,.55,low,beam+.2,timber)
  }
}
/** Opening with a round head, drawn on a wall that faces `s`. */
function arch(d:Pen,at:At,v:number,s:number,w:number,spring:number,color:number,ring:number){
  const n=12,r=w/2,o=s*.05
  const e=(i:number,k=1)=>[-Math.cos(Math.PI*i/n)*r*k,spring+Math.sin(Math.PI*i/n)*r*k] as const
  const p=(u:number,y:number,out=o)=>d.at(at(u,v+out),y)
  d.b.quad('paint',p(-r,0),p(r,0),p(r,spring),p(-r,spring),color)
  for(let i=0;i<n;i++){
    const [a,b]=[e(i),e(i+1)],[f,g]=[e(i,1.2),e(i+1,1.2)]
    d.b.quad('paint',p(0,spring),p(...a),p((a[0]+b[0])/2,(a[1]+b[1])/2),p(...b),color)
    d.b.quad('base',p(...a,s*.09),p(...b,s*.09),p(...g,s*.09),p(...f,s*.09),i%2?ring:ring-0x0c0c0c,2)
  }
}

/** Heunginjimun (#21751): two roofs over a stone podium with stairs on both
 *  sides, and the half round outer wall in front of it. */
function eastGate(d:Pen){
  // Moved a little along its width, away from the lane at the north end.
  const place=axes(2806,-569,1.375),at:At=(u,v)=>place(u-2,v),cv=-14,l=12,top=7
  box(d,at,0,cv,29,l,-3,top,stone,0x8f8b83)
  for(const s of [-1,1]){
    // Stepped flanks of the podium.
    for(let i=0;i<8;i++)box(d,at,s*(14.5+(i+.5)*.95),cv,.95,l-2,-3,top*(1-(i+1)/9),i%2?stone:pale,0x9b968c)
    arch(d,at,cv+s*l/2,s,5.2,3.4,0x201f1d,pale)
    // Low brick parapet on the podium.
    const a=at(-14.3,cv+s*(l/2-.2)),z=at(14.3,cv+s*(l/2-.2))
    for(const [p,q] of [[a,z],[z,a]] as const)d.wall(p,q,top,top+.95,0x8a7f74,.12)
  }
  storey(d,at,cv,23,8.4,top,10.5,5)
  hip(d,at,cv,[15.2,7.4],10.4,3,.62)
  storey(d,at,cv,20.6,6.4,12.6,15.6,5)
  hip(d,at,cv,[14.2,6.9],15.5,5,1)
  // Plastered ridge with an ornament at both ends.
  box(d,at,0,cv,14.6,.5,20.2,21.1,plaster,tiles)
  for(const s of [-1,1])box(d,at,s*7.4,cv,.7,.6,20.2,22,0x5d6163)
  // Outer wall, open at one end beside the podium.
  const n=22,c=cv+l/2+1.5,r=[19.6,23.4],end=(i:number)=>-.5*Math.PI+Math.PI*(.06+.94*i/n)*1
  for(let i=1;i<n;i++){
    const [t,u]=[end(i),end(i+1)],q=(k:number,e:number)=>at(Math.sin(e)*k,c+Math.cos(e)*k)
    d.prism(d.turn([q(r[0],t),q(r[0],u),q(r[1],u),q(r[1],t)]),-3,5.9,i%2?stone:0xa19b91,0x8f8b83)
    // Battlements with a gap between two of them.
    const g=(u-t)*.1
    d.prism(d.turn([q(r[1]-.8,t+g),q(r[1]-.8,u-g),q(r[1],u-g),q(r[1],t+g)]),5.9,7.2,0x8a7f74,tiles)
  }
}
/** Jangchung Arena: a ribbed pale dome on a round hall (#1798, #3404). */
function arena(d:Pen){
  const x=2546,z=869,n=36,r=35,wall=9.4,rings=7
  const plan=d.turn(round(x,z,r,n))
  // The street climbs along the hall, so the foot reaches far down.
  d.prism(plan,-8,wall,0xc9c4b8,0xb9b8b2)
  plan.forEach((a,i)=>{
    const q=plan[(i+1)%n]
    // Dark glass on the ground floor and a strip below the eaves.
    d.pane(a,q,.06,.94,.4,3.6,0x33424a,i);d.pane(a,q,.03,.97,6.2,8.2,0x3d5058,i+50)
    d.wall(a,q,4.1,5.3,0xe2e0d8,.7)
  })
  const p=(i:number,j:number)=>{
    const t=j/rings,k=(r+1.8)*(1-t),e=2*Math.PI*i/n
    return d.at([x+k*Math.cos(e),z+k*Math.sin(e)],wall-.2+11.5*(1-(1-t)**2)*.98)
  }
  for(let i=0;i<n;i++){
    for(let j=0;j<rings;j++){
      const last=j===rings-1
      d.b.quad('base',p(i,j),p(i+1,j),last?p(i+1,j+1).lerp(p(i+1,j),.02):p(i+1,j+1),last?p(i,j+1).lerp(p(i,j),.02):p(i,j+1),i%2?0xe4e5e2:0xd6d8d6,6)
    }
    const a=p(i,0),q=p(i+1,0),drop=(v:Vector3)=>{const w=v.clone();w.y-=1.1;return w}
    d.b.quad('paint',drop(a),drop(q),q,a,0xe9e9e5)
  }
  // Entrance towards the station.
  const at=axes(x,z,Math.PI-.3)
  box(d,at,0,r+2.2,17,6,-8,4.6,0xd8d5cc,0xb9b8b2)
  box(d,at,0,r+5.25,14,.2,.1,3.6,0x2f3c43)
}
/** Independence Gate (#22898): a granite arch about 14 m high and 11.5 m
 *  wide, with a parapet. Its way through runs square to the flyover. */
function independence(near:Pen){
  // The lawn lies 3.4 m below the building that this is drawn with.
  const d=new Pen(near.b,near.y-3.4,near.mode)
  const at=axes(-1648,-668,Math.atan2(-.629,-.777)),w=11.5,l=6.2,r=2.5,spring=5.6
  // Two piers, and the masonry over the way through.
  for(const s of [-1,1])box(d,at,s*(w/2+r)/2,0,w/2-r,l,-3,12.4,0xa59f93)
  const n=12,e=(i:number)=>[-Math.cos(Math.PI*i/n)*r,spring+Math.sin(Math.PI*i/n)*r] as const
  for(let i=0;i<n;i++){
    const [a,b]=[e(i),e(i+1)]
    for(const s of [-1,1]){
      const p=(u:number,y:number,o=0)=>d.at(at(u,s*(l/2+o)),y)
      d.b.quad('base',p(...a),p(...b),p(b[0],12.4),p(a[0],12.4),0xa59f93,2)
      const k=1.24,c=(q:readonly [number,number])=>[q[0]*k,spring+(q[1]-spring)*k] as const
      d.b.quad('base',p(...a,.08),p(...b,.08),p(...c(b),.08),p(...c(a),.08),i%2?0xbdb7aa:0xaea89b,2)
    }
    d.b.quad('base',d.at(at(a[0],-l/2),a[1]),d.at(at(b[0],-l/2),b[1]),d.at(at(b[0],l/2),b[1]),d.at(at(a[0],l/2),a[1]),0x8d877b,2)
  }
  // Mouldings, pilasters, name stone, parapet and the four corner posts.
  for(const [low,high,out] of [[5.1,5.6,.25],[10.4,10.9,.3],[12.4,12.9,.45]])
    for(const s of [-1,1]){
      box(d,at,s*(w/2+r+.2)/2,0,w/2-r+(out as number),l+2*(out as number),low,high,0xb9b3a6)
      if(low>9)box(d,at,0,s*(l/2+(out as number)/2),2*r+1,out as number,low,high,0xb9b3a6)
    }
  box(d,at,0,0,2*r+.2,l,12.3,12.6,0xb9b3a6)
  for(const s of [-1,1]){
    box(d,at,0,s*(l/2+.1),3.4,.2,9.1,10.2,0xd0cbbf)
    for(const k of [-1,1]){
      box(d,at,k*(w/2-.7),s*(l/2+.12),.9,.24,0,10.4,0xb4aea1)
      box(d,at,k*(w/2-.25),s*(l/2-.25),1,1,12.9,14.3,0xb9b3a6)
      box(d,at,k*(w/2-.1),0,.35,l-1.4,12.9,13.8,0xb0aa9d)
    }
    for(let i=-4;i<=4;i++)box(d,at,i*1.05,s*(l/2-.1),.55,.3,12.9,13.7,0xb0aa9d)
    box(d,at,0,s*(l/2-.1),w-1.4,.4,13.7,13.95,0xb9b3a6)
  }
}

export const line34Blocks:Record<string,Block>={
  '2806,-569':{height:21,draw:eastGate},
  '2546,869':{height:20,draw:arena},
  // The common data repeats the arena as a larger square.
  '2536,865':{height:6},
  // A park building of the common data in plain form. Independence Gate has no
  // footprint there, so it is drawn together with this neighbour.
  '-1684,-664':{height:9,form:{kind:'grid',h:9,floors:2,bay:4,base:1.2,open:[.6,.5],wall:0xa67a66,pane:0x3d4a50},
    plan:[[-1,-1],[1,-1],[1,1],[-1,1]].map(([a,b])=>axes(-1684,-664,1.084)(a*16,b*8)),draw:independence}
}
