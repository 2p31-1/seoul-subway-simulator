import {HALF,type Batch} from '../geometry.ts'
import {gapAt,sidingAt} from '../way.ts'
import {pave,street as ground} from './forecourt.ts'
import type {Course,Platform} from '../../course.ts'

// Gonjiam. Two long walls of green glass stand outside the loops, lowest over
// the entrance, and end in cream fins with a yellow edge. A panelled beam and
// a grid of pipes cross the four tracks at both ends (y1SC3C0GhiI 1311-1317
// and 1377-1386 s, photographs 19312, 19773 and 25619). Lengths come from the
// angle of view of the footage, scaled on the platform spacing.
const cream=0xeae6d6,frame=0xe6dfc6,yellow=0xd3d33c,panel=0xd6dbca,glass=0x3f9c86,pillar=0xe6e6df
const street=-6.5,crown=13.4

/** Distance along the station, towards Yeoju, of the walls and their ends. */
export const gonjiam={from:-88,to:56}
const roofline:[number,number][]=[[-68,7.6],[-15,5.6],[5,5.6],[36,7.6]]
export function gonjiamTop(t:number){
  if(t<=roofline[0][0])return roofline[0][1]
  for(let i=1;i<roofline.length;i++){
    const [q,y]=roofline[i],[p,h]=roofline[i-1]
    if(t<=q)return h+(y-h)*(t-p)/(q-p)
  }
  return roofline.at(-1)![1]
}
/** Inner face of the wall on one side, clear of the loop. */
export function gonjiamWall(c:Course,st:Platform,side:number){
  const reach=Math.abs(sidingAt(c,st.d))+3.75
  return side<0?-reach:gapAt(c,st.d)+reach
}

export function gonjiamWalls(b:Batch,st:Platform,name?:string){
  const c=b.course,dir=c.dir,gap=gapAt(c,st.d),mid=gap/2
  const d=(t:number)=>st.d+dir*t,p=(t:number,x:number,y:number)=>b.coord(d(t),x,y)
  const loop=Math.abs(sidingAt(c,st.d))/2
  for(const s of [-1,1]){
    const wall=gonjiamWall(c,st,s),x=(out:number)=>wall+s*out
    const [a,z]=[Math.min(d(gonjiam.from+6),d(gonjiam.to-6)),Math.max(d(gonjiam.from+6),d(gonjiam.to-6))]
    // Panelled band from the edge of the deck to the sill of the glass.
    b.sweep('base',a,z,[[x(0),-.9],[x(0),1.5],[x(.45),1.5],[x(.45),-1.6]],cream,2.4,4)
    const bays=26,pitch=(36+68)/bays
    for(let i=0;i<=bays;i++){
      const t=-68+i*pitch,h=gonjiamTop(t)
      b.box('paint',d(t),x(.12),(1.5+h)/2,.2,h-1.5,.2,frame)
      if(i===bays)break
      const u=t+pitch,k=gonjiamTop(u)
      b.quad('glass',p(t,x(.3),1.5),p(u,x(.3),1.5),p(u,x(.3),k),p(t,x(.3),h),glass)
      b.quad('glass',p(t,x(.34),1.5),p(u,x(.34),1.5),p(u,x(.34),k),p(t,x(.34),h),glass)
      for(const v of [1/3,2/3,1])b.rod('paint',p(t,x(.12),1.5+(h-1.5)*v),p(u,x(.12),1.5+(k-1.5)*v),v===1?.13:.07,frame)
      // Inner braces, a pair to every other bay.
      b.rod('paint',p(t,x(-.1),i%2?h:1.6),p(u,x(-.1),i%2?1.6:k),.055,frame)
    }
    // White colonnade under the band and slabs along the pavement (19773, 25619).
    // The doors under the dark canopy have yellow columns of their own, and the
    // hall reaches past the line of columns on the other side.
    for(let t=-76;t<=44;t+=8){
      if(s===dir?t>-28&&t<18:t>-46&&t<36)continue
      const q=d(t),foot=Math.min(-3,ground(b,q,x(3.1)))
      b.box('base',q,x(3.1),(foot-.4-1.7)/2,.6,-1.7-foot+.4,.6,pillar)
    }
    b.sweep('base',a,z,[[x(.4),-1.7],[x(3.6),-1.7],[x(3.6),-.95],[x(.4),-.7]],pillar,2.4,4)
    pave(b,d(dir>0?gonjiam.from:gonjiam.to),d(dir>0?gonjiam.to:gonjiam.from),x(.6),x(9),'slab')
    for(const e of [-1,1]){
      const end=e<0?gonjiam.from:gonjiam.to,low=e<0?-68:36,high=end-e*8
      // Solid panel between the glass and the fin, higher towards the fin.
      const plate=(out:number)=>b.quad('base',p(low,x(out),1.5),p(high,x(out),1.5),p(high,x(out),10.8),p(low,x(out),7.6),cream)
      plate(0);plate(.5)
      b.quad('base',p(low,x(0),7.6),p(high,x(0),10.8),p(high,x(.5),10.8),p(low,x(.5),7.6),panel)
      b.quad('base',p(high,x(0),1.5),p(high,x(.5),1.5),p(high,x(.5),10.8),p(high,x(0),10.8),cream)
      for(let i=0;i<3;i++)b.box('rubber',d((low+high)/2+e*.6),x(.52),3+i*1.5,.05,.34,7.4-i*.5,0x59605a)
      fin(b,p,end,e,x)
      // Blue letters on the upper half, leaning out with the face (19773).
      if(name)b.face(name,d(end-e*3),x(2.2+5*.7+.1),street+(crown-street)*.7,14,2.8,s*HALF,0xffffff,Math.atan(5/(crown-street)))
    }
  }
  for(const e of [-1,1]){
    const end=e<0?gonjiam.from:gonjiam.to,post=end-e*18
    const left=gonjiamWall(c,st,-1),right=gonjiamWall(c,st,1),span=right-left
    b.box('base',d(end),mid,12.3,span+12.6,2.2,3,panel)
    b.box('paint',d(end+e*1.52),mid,13.32,span+12.6,.16,.05,yellow)
    // Lattice under the beam.
    for(const y of [9.5,11])b.box('paint',d(end),mid,y,span+3.4,.2,.2,frame)
    const cells=12,w=(span+3.4)/cells
    for(let i=0;i<cells;i++){
      const u=left-1.7+i*w
      b.rod('paint',p(end,u,i%2?11:9.5),p(end,u+w,i%2?9.5:11),.06,frame)
      b.box('paint',d(end),u,10.25,.12,1.5,.12,frame)
    }
    // Pipes at one level, on two columns standing on the platform axes.
    b.rod('paint',p(post,left,9.6),p(post,right,9.6),.24,frame)
    for(const x of [left+1.2,-loop,mid,gap+loop,right-1.2]){
      b.rod('paint',p(post,x,9.6),p(end,x,9.6),.2,frame)
      b.pole('paint',d(post),x,9.6,.32,.5,yellow)
    }
    for(const x of [-loop,gap+loop]){
      const foot=e<0?-.4:1.1
      b.pole('paint',d(post),x,(foot+9.6)/2,.25,9.6-foot,frame)
      b.pole('cement',d(post),x,foot+.25,.42,.5,0x9b9a92)
    }
  }
}
// Leans outwards and widens upwards, standing on the street.
function fin(b:Batch,p:(t:number,x:number,y:number)=>ReturnType<Batch['coord']>,end:number,e:number,x:(out:number)=>number){
  const at=(top:boolean,far:boolean,out:boolean)=>p(
    end+e*(top?far?4:-9:far?-3.6:-8),x(top?out?7.2:3.2:out?2.2:0),top?crown:street)
  const [a,q,r,s]=[at(false,false,true),at(false,true,true),at(true,true,true),at(true,false,true)]
  const [t,u,v,w]=[at(false,false,false),at(false,true,false),at(true,true,false),at(true,false,false)]
  b.quad('base',a,q,r,s,cream)
  b.quad('base',t,u,v,w,cream)
  b.quad('base',q,u,v,r,cream)
  b.quad('paint',a,t,w,s,yellow)
  b.quad('paint',s,r,v,w,yellow)
  // Yellow border and three slots on the street face.
  const face=(m:number,n:number,lift=.04)=>{
    const g=a.clone().lerp(q,m),h=s.clone().lerp(r,m),o=g.lerp(h,n)
    const away=a.clone().sub(t).setY(0).normalize().multiplyScalar(lift)
    return o.add(away)
  }
  b.quad('paint',face(0,.955),face(1,.955),face(1,1),face(0,1),yellow)
  b.quad('paint',face(0,.3),face(.12,.3),face(.08,1),face(0,1),yellow)
  for(const n of [.13,.19,.25])b.quad('rubber',face(.14,n),face(.72,n),face(.72,n+.018),face(.14,n+.018),0x59605a)
}
