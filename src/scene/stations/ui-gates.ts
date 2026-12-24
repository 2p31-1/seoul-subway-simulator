import type {Course,Platform} from '../../course.ts'
import {type Batch,HALF} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Dress} from '../concourse.ts'

// Solbat Park to Hwagye on the Ui line. The fare gates stand on the level of
// the platform for Sinseol-dong: the side wall is open for a bay and the
// screen doors can be seen from outside the gates (photographs 32959, 20217,
// 32961, 26643, 32963 and 32965). Which bay it is, and the depth of the room,
// are estimates.
const level=['S111','S112','S113','S114']
export const uiLevel=(c:Course,st:Platform)=>c.line.code==='Kl'&&level.includes(st.stop.code)
/** The bay seen along the ride to Sinseol-dong, before the middle. */
const bay=[-13,-3.4] as const,deep=9.4,line=1.7
/** Ends of the opening in the wall whose inner side faces `sign`. */
export function uiOpening(c:Course,st:Platform,sign:number):[number,number]|undefined{
  if(!uiLevel(c,st)||sign!==c.dir)return
  return [st.d+Math.min(...bay.map(v=>v*c.dir)),st.d+Math.max(...bay.map(v=>v*c.dir))]
}

const riser=.157,tread=.292,steps=13,lime=0xa3c62f,dark=0x2a2d2f,steel=0xb4b9ba
export function uiGates(b:Batch,opening:[number,number],wall:number,s:number,f:number,y:number,dress:Dress,labels:{exit:string,platform:string,map?:string},pillar=false){
  const dir=b.course.dir,[a,z]=opening,mid=(a+z)/2,top=y+.043,key='wall-'+dress.finish.wall,pitch=finishPitch[key as keyof typeof finishPitch]
  // `u` runs outwards from the platform wall, `v` along the ride to Sinseol-dong.
  const X=(u:number)=>wall-s*u,D=(v:number)=>mid+dir*v,half=(z-a)/2,rear=X(deep)
  const span=(p:number,q:number)=>[Math.min(p,q),Math.max(p,q)] as const
  const flat=(k:string,d0:number,d1:number,u0:number,u1:number,h:number,color:number,tile:number,lum?:number)=>{
    const [p,q]=span(d0,d1),[l,r]=span(X(u0),X(u1));b.sweep(k,p,q,[[l,h,lum],[r,h,lum]],color,tile)
  }
  const sheet=(k:string,d0:number,x0:number,d1:number,x1:number,low:number,high:number,color:number,tile=1)=>
    b.quad(k,b.coord(d0,x0,low),b.coord(d0,x0,high),b.coord(d1,x1,high),b.coord(d1,x1,low),color,tile)
  flat('paving',a,z,0,deep,f,dress.floor,finishPitch.paving)
  flat('ceiling-panel',a,z,0,deep,top,dress.ceiling,finishPitch['ceiling-panel'],dress.finish.ceiling)
  const skirt=(d0:number,x0:number,d1:number,x1:number,low=f,high=top)=>{
    sheet(key,d0,x0,d1,x1,low,high,dress.wall,pitch)
  }
  // The way up to the street leaves through the end wall, outside the gates.
  const wide=2.4,near=deep-.25-wide,far=deep-.25,mouth=D(half)
  skirt(D(-half),wall,D(-half),rear);skirt(D(-half),rear,D(half),rear)
  skirt(mouth,wall,mouth,X(near));skirt(mouth,X(far),mouth,rear)
  for(const [d,u0,u1] of [[D(-half+.012),0,deep],[D(half-.012),0,near]] as const)sheet('base',d,X(u0),d,X(u1),f,f+.12,dark)
  sheet('base',D(-half),rear+s*.012,D(half),rear+s*.012,f,f+.12,dark)
  const x=X((near+far)/2),end=D(half+steps*tread),rise=steps*riser
  for(let j=0;j<steps;j++){
    const h=(j+1)*riser,t=Math.min(h,.34)
    b.box('base',D(half+(j+.5)*tread),x,f+h-t/2,wide,t,tread+.002,0x9f9e9b)
    b.box('base',D(half+(j+.05)*tread),x,f+h-.012,wide+.004,.03,.05,0xb7b6b2)
  }
  for(const u of [near,far]){
    b.quad(key,b.coord(mouth,X(u),f),b.coord(mouth,X(u),top),b.coord(end,X(u),top+rise),b.coord(end,X(u),f+rise),dress.wall,pitch)
    b.rod('steel',b.coord(mouth,X(u+(u===near?.09:-.09)),f+.9),b.coord(end,X(u+(u===near?.09:-.09)),f+rise+.9),.022,0xd3d6d7)
  }
  b.quad('base',b.coord(mouth,X(near),top),b.coord(mouth,X(far),top),b.coord(end,X(far),top+rise),b.coord(end,X(near),top+rise),0xd5d6d5)
  sheet('base',end,X(near),end,X(far),f+rise,top+rise,0x9ea3a5)
  const tile=(d0:number,d1:number,u0:number,u1:number,dots=false)=>flat(dots?'bumps':'ribs',d0,d1,u0,u1,f+.014,0xf4e2b4,.3)
  tile(D(half-.75),D(half-.15),near,far,true)

  // Six housings leave five ways, the last one wide. They stand across the
  // room, with lime ends under dark rounded tops.
  // At Solbat Park a square pillar behind glass parts the line, four housings
  // on one side and three on the other (26642, 32959).
  const lane=.92,posts=pillar?[-3.94,-3.02,-2.1,-1.18,1.18,2.1,3.4]:[0,1,2,3,4].map(i=>-half+1.5+i*lane)
  if(!pillar)posts.push(posts[4]+1.3)
  const last=posts.length-1
  for(const [i,v] of posts.entries()){
    const d=D(v)
    b.box('steel',d,X(line),f+.49,1.2,.98,.27,steel)
    b.box('rubber',d,X(line),f+1.0,1.16,.06,.25,dark)
    for(const o of [-1,1]){
      b.box('paint',d,X(line+o*.62),f+.5,.05,1,.28,lime)
      b.box('rubber',d,X(line+o*.648),f+.8,.012,.17,.16,0x15191b)
      const open=i===posts.length-1||(i%3===0?o<0:o>0)
      b.box(open?'light':'red',d,X(line+o*.656),f+.81,.008,.075,.075,open?0x35e070:0xffffff)
      for(const q of [-1,1])b.box('rubber',d+q*.139,X(line+o*.3),f+.72,.4,.24,.008,dark)
    }
    b.face('shadow',d,X(line),f+.012,1.7,.7,0,0xffffff,-HALF)
  }
  // Tubes and glass close the rest of the line.
  const fence=(p:number,q:number)=>{
    const n=Math.max(1,Math.round((q-p)/1.35)),l=(q-p)/n
    for(let i=0;i<n;i++){
      const m=D(p+(i+.5)*l),w=l-.09
      for(const o of [-1,1])b.pole('steel',m+o*w/2,X(line),f+.54,.024,1.08,0xc3c8c9)
      for(const [h,t] of [[1.08,.045],[.2,.035]])b.box('steel',m,X(line),f+h,t,t,w,0xc3c8c9)
      b.box('glass',m,X(line),f+.62,.014,.7,w-.14,0xa9d3cd)
    }
  }
  fence(-half+.08,posts[0]-.16);fence(posts[last]+.16,half-.08)
  if(pillar){
    // White sheets on all four sides, the glass stands in front of its foot.
    const w=.88,x=X(line)
    for(const o of [-1,1]){
      sheet(key,D(-w/2),x+o*w/2,D(w/2),x+o*w/2,f,top,dress.wall,pitch)
      sheet(key,D(o*w/2),x-w/2,D(o*w/2),x+w/2,f,top,dress.wall,pitch)
      for(const q of [-1,1])b.pole('steel',D(q*.98),x+o*.56,f+.54,.024,1.08,0xc3c8c9)
      b.box('steel',D(0),x+o*.56,f+1.08,.045,.045,1.96,0xc3c8c9)
      b.box('steel',D(o*.98),x,f+1.08,1.12,.045,.045,0xc3c8c9)
      b.box('steel',D(0),x+o*.56,f+.2,.035,.035,1.96,0xc3c8c9)
      b.box('glass',D(0),x+o*.56,f+.62,.014,.7,1.82,0xa9d3cd)
    }
    b.box('base',D(0),x,f+.06,w+.02,.12,w+.02,dark)
  }
  // The guide leads from the doors through the wide way to the stairs.
  const way=D((posts[last-1]+posts[last])/2),turn=(near+far)/2
  flat('ribs',way-.15,way+.15,-1.2,line-.75,f+.014,0xf4e2b4,.3);flat('ribs',way-.15,way+.15,line+.75,turn+.15,f+.014,0xf4e2b4,.3)
  tile(way,D(half-.75),turn-.15,turn+.15)

  // Black signs over both sides of the gates.
  const board=(u:number,o:number,label:string)=>{
    const at=D(pillar?2.3:(posts[0]+posts[last])/2),h=f+2.52
    b.box('rubber',at,X(u),h,.1,.42,2.5,0x24282b);b.face(label,at,X(u)+o*s*.056,h,2.4,.38,o*s*HALF)
    for(const q of [-.9,.9])b.box('steel',at+q,X(u),(h+.2+top)/2,.03,top-h-.2,.03,0x7f888b)
  }
  board(line-.5,1,labels.exit);board(line+.9,-1,labels.platform)
  // Square panels in rows and a line of round lamps over the gates.
  for(const u of [4.2,7.2])for(const v of [-3,0,3]){
    b.box('steel',D(v),X(u),top-.02,.66,.045,.66,0xc6c9c8);b.box('lamp',D(v),X(u),top-.046,.56,.02,.56,0xe8f0ff)
    b.face('glint',D(v),X(u),f+.02,1.6,1.6,0,0xe8f0ff,-HALF)
  }
  for(const v of [-3.6,-1.2,1.2,3.6])b.pole('lamp',D(v),X(line+.1),top-.012,.1,.02,0xe8f0ff)
  // Two ticket machines with lime panels by the end wall, a map beside them.
  for(const u of [4.1,5.1]){
    const d=D(-half+.4)
    b.box('base',d,X(u),f+.98,.9,1.96,.76,0x44494c)
    b.box('paint',d+dir*.385,X(u),f+1.12,.72,.42,.012,lime);b.box('light',d+dir*.39,X(u),f+1.5,.46,.26,.014,0x5d8ea8)
    b.box('rubber',d+dir*.386,X(u),f+.62,.5,.34,.014,dark)
  }
  if(labels.map)b.face(labels.map,D(0),rear+s*.03,f+1.55,3.6,.9,s*HALF)
}
