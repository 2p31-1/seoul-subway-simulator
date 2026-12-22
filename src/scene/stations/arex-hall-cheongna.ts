import {across,along,type Shed} from './arex-parts.ts'
import {bar,front,ground,mass,panel,pillar,title,type Spot} from './arex-hall-parts.ts'

// Cheongna International City. A long passage with moving walkways crosses
// Gyeongmyeong-daero to a glass wedge on the far side. Its silver roof starts
// at a raking prow and falls to a covered walk. The outline follows two
// front photographs; it is set behind the footway OSM 932904664 and the
// height is adapted to the raised track of the game.
const silver=0xc9cccb,glass=0x4f8580,frame=0x9fb1b0,floor=7.62,top=11.2
const ridge:[number,number][]=[[-46,13.6],[-22,13.4],[8,8.3],[27,3.6],[46,-.6]]
const roof=(t:number)=>{
  const i=Math.max(1,Math.min(ridge.length-1,ridge.findIndex(([u])=>u>=t)))
  const [a,h]=ridge[i-1],[b,k]=ridge[i]
  return h+(k-h)*(t-a)/(b-a)
}
export function cheongnaHall(s:Shed,lo:number){
  const {left,right}=s.aprons[0],m=across(s,(left+right)/2)
  const shed=Math.min(across(s,lo),across(s,s.gap-lo))
  const back=-83,face=-97,y0=ground(s,0,face)
  // Enclosed landing over the stairs, open towards the platform below.
  const a=-7.4,knee=2.4,z=19,w=2.5
  const low=(t:number)=>t<knee?4.9+(floor-5.35)*Math.max(0,(t+1.5)/(knee+1.5)):floor-.45
  const high=(t:number)=>t<knee?5.2+(top-5.2)*(t-a)/(knee-a):top
  const cuts=[a,-1.5,knee,8.4,z]
  for(let i=1;i<cuts.length;i++){
    const t=cuts[i-1],u=cuts[i]
    for(const k of [-1,1]){
      const q=m+k*w
      if(k<0&&t===8.4)continue
      panel(s,'base',[t,q,low(t)],[u,q,low(u)],[u,q,high(u)],[t,q,high(t)],0xd9dcda)
      if(t<knee)continue
      const n=Math.max(1,Math.round((u-t)/2.6))
      for(let j=0;j<n;j++){
        const at=t+(j+.5)*(u-t)/n
        mass(s,'base',at,q,9.45,.07,1.5,1.9,0x5b777a)
        for(const o of [-.97,0,.97])mass(s,'paint',at+o,q,9.45,.11,1.5,.07,0xe8eae8)
      }
    }
    panel(s,'base',[t,m-w-.15,high(t)],[t,m+w+.15,high(t)],[u,m+w+.15,high(u)],[u,m-w-.15,high(u)],0x9da4a5)
    panel(s,'base',[t,m-w,high(t)-.12],[t,m+w,high(t)-.12],[u,m+w,high(u)-.12],[u,m-w,high(u)-.12],0xe8e8e2)
    if(t>=knee)mass(s,'base',(t+u)/2,m,floor-.24,2*w,.42,u-t,0xb4b6b3)
  }
  panel(s,'base',[z,m-w,floor-.45],[z,m+w,floor-.45],[z,m+w,top],[z,m-w,top],0xd9dcda)
  // Passage across the southern track, with rounded cream window frames.
  const span=m-w-back,centre=(m-w+back)/2,wide=(z-8.4),axis=(z+8.4)/2
  mass(s,'cement',axis,centre,floor-.28,span,.5,wide,0xb2b4b0)
  mass(s,'base',axis,centre,top+.12,span,.3,wide+.5,0xaab0b1)
  for(const t of [8.4,z]){
    panel(s,'base',[t,m-w,floor-.5],[t,back,floor-.5],[t,back,floor+.8],[t,m-w,floor+.8],0xe5e2d6)
    panel(s,'base',[t,m-w,top-.7],[t,back,top-.7],[t,back,top],[t,m-w,top],0xe5e2d6)
    panel(s,'glass',[t,m-w,floor+.8],[t,back,floor+.8],[t,back,top-.7],[t,m-w,top-.7],0x9db8b8)
    const n=Math.max(2,Math.round(span/4.2))
    for(let i=0;i<=n;i++)mass(s,'base',t,m-w-span*i/n,floor+1.85,.7,2.2,.16,0xe5e2d6)
  }
  for(const q of [shed-4.4,shed-24,-46.5,back+1.4])for(const t of [9.4,z-1])
    pillar(s,'paint',t,q,ground(s,t,q)-.4,floor-.5,.4,0xb9bab5)

  // Folded roof with a deep silver edge towards the plaza.
  for(let i=1;i<ridge.length;i++){
    const [t,h]=ridge[i-1],[u,k]=ridge[i],over=face-2.2
    panel(s,'base',[t,over,h+.75],[t,back+1.4,h+.75],[u,back+1.4,k+.75],[u,over,k+.75],silver)
    panel(s,'base',[t,over,h],[t,back+1.4,h],[u,back+1.4,k],[u,over,k],0xd9dad5)
    for(const q of [over,back+1.4])panel(s,'base',[t,q,h],[u,q,k],[u,q,k+.75],[t,q,h+.75],0xdcddd8)
    const n=Math.round((u-t)/1.4)
    for(let j=0;j<n;j++){
      const at=t+j*(u-t)/n,y=roof(at)+.78
      bar(s,[at,over,y],[at,back+1.4,y],.03,0xa3aaac)
    }
  }
  for(const [t,h] of [ridge[0],ridge.at(-1)!])
    panel(s,'base',[t,face-2.2,h],[t,back+1.4,h],[t,back+1.4,h+.75],[t,face-2.2,h+.75],0xdcddd8)
  // The glass leans out below the prow, so its foot starts further along.
  const foot=(y:number)=>-20-21*Math.max(0,(y-y0)/(13.4-y0))
  const edge=27,low0=y0+.35
  for(const q of [face,back]){
    const cuts=[-20,-8,8,18,edge]
    panel(s,'glass',[foot(13.4),q,roof(foot(13.4))],[-20,q,low0],[-20,q,roof(-20)],[-20,q,roof(-20)],glass)
    for(let i=1;i<cuts.length;i++)
      panel(s,'glass',[cuts[i-1],q,low0],[cuts[i],q,low0],[cuts[i],q,roof(cuts[i])],[cuts[i-1],q,roof(cuts[i-1])],glass)
    for(let t=-20;t<=edge;t+=2.35)mass(s,'paint',t,q,(low0+roof(t))/2,.1,roof(t)-low0,.08,frame)
    for(let t=-38;t<-20;t+=2.35){
      const y=y0+(-20-t)/21*(13.4-y0)
      if(y<roof(t))mass(s,'paint',t,q,(y+roof(t))/2,.1,roof(t)-y,.08,frame)
    }
    for(let y=y0+2.4;y<13;y+=2.2){
      let u=edge
      while(u>foot(y)&&roof(u)<y)u-=.5
      if(u>foot(y)+1)mass(s,'paint',(foot(y)+u)/2,q,y,.1,.08,u-foot(y),frame)
    }
    bar(s,[-20,q,low0],[foot(13.4),q,13.2],.16,silver)
    // Pale diagonals of the stair and escalator behind the glass.
    if(q===face)for(const o of [0,7.5]){
      const from:Spot=[14-o,q+1.2,y0+.8],to:Spot=[-20-o,q+1.2,7.7]
      bar(s,from,to,.22,0xc4d0d0)
    }
  }
  panel(s,'glass',[-20,face,low0],[-20,back,low0],[foot(13.4),back,13.2],[foot(13.4),face,13.2],glass)
  mass(s,'base',0,(face+back)/2,floor-.3,back-face-.6,.5,38,0xb9bbb7)
  // Tapered metal wall that carries the station name.
  const sign=face-.5
  panel(s,'base',[15.8,sign,y0],[20.4,sign,y0],[25,sign-1.4,roof(25)+.1],[11,sign-1.4,roof(11)+.1],silver)
  panel(s,'base',[15.8,sign,y0],[11,sign-1.4,roof(11)+.1],[11,face,roof(11)],[15.8,face,y0],0xb6bab9)
  panel(s,'base',[20.4,sign,y0],[25,sign-1.4,roof(25)+.1],[25,face,roof(25)],[20.4,face,y0],0xb6bab9)
  for(let i=1;i<9;i++){
    const u=i/9,at=11+14*u
    bar(s,[15.8+4.6*u,sign-.03,y0],[at,sign-1.43,roof(at)],.03,0x959c9d)
  }
  title(s,17.7,sign-1.15,y0+(roof(18)-y0)*.62,7.4,-1)
  // Covered walk of dark steel, from the low end to the bus stop.
  front(s,edge,40,face+1,y0,y0+3,1.4,glass,frame)
  for(let t=30;t<=70;t+=8){
    const q=face-6,y=ground(s,t,q)
    for(const o of [-1.7,1.7])pillar(s,'paint',t,q+o,y-.3,y+3.2,.09,0x4d5355)
    mass(s,'paint',t,q,y+3.25,4.4,.18,.14,0x4d5355)
    if(t<70)panel(s,'base',[t,q-2.3,y+3.4],[t,q+2.3,y+3.4],[t+8,q+2.3,ground(s,t+8,q)+3.4],[t+8,q-2.3,ground(s,t+8,q)+3.4],0x5b6062)
  }
  mass(s,'granite',4,face-1.4,y0-.14,3.6,.3,50,0xb6b2aa)
  s.b.box('cement',along(s,4),across(s,(face+back)/2),y0-.2,back-face,.5,48,0x9fa09c)
}
