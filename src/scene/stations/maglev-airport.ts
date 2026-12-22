import {Vector3} from 'three'
import {along,type Shed} from './arex-parts.ts'
import {railStreet} from '../rail-ground.ts'
import {random} from '../geometry.ts'
import {pine} from '../pine.ts'
import {tree} from '../seoul-facades.ts'
import {length,Pen,type P} from './town-parts.ts'

// Terminal 1 behind the transportation centre, the two car park towers and
// the road under the guideway, as seen by trains that come from stop 102.
// Plans are OpenStreetMap outlines (relation 3917466, ways 1378328403 and
// 1378328404). Heights, bays and planting are read from the cab film
// Z7a0anGkY_A, 600 to 633 s.
const GROUND=-7.3
/** u metres beyond the stop, towards the terminal, and v to the right of it. */
const map=(u:number,v:number):P=>[-46438-.562*u+.827*v,13166-.827*u-.562*v]
/** Departures front of the raised central hall, and the back of its roof. */
const front=[[88,-279],[122,-247],[147,-209],[168,-166],[182,-125],[193,-81],[199,-36],[200,0],[199,30],[196,55],[188,97],[173,145],[154,184],[129,226],[96,266]]
const rear=[[260,300],[285,271],[308,226],[320,194],[338,143],[353,72],[358,21],[358,-20],[355,-71],[341,-149],[328,-190],[316,-226],[288,-280],[270,-312]]
// Lower wings and piers.
const wings=[
  [[88,-279],[130,-321],[161,-350],[130,-382],[89,-413],[66,-443],[75,-469],[96,-478],[123,-467],[172,-426],[227,-371],[264,-321],[288,-280],[200,-120]],
  [[96,266],[139,306],[170,332],[148,357],[106,395],[70,424],[78,452],[100,460],[128,450],[186,400],[230,350],[266,302],[285,271],[200,120]],
  [[316,-226],[517,-300],[602,-340],[637,-333],[649,-300],[626,-272],[540,-242],[333,-176]],
  [[337,143],[545,211],[642,235],[663,265],[648,297],[616,301],[527,269],[321,192]]
]
const towers=[[[-216,219],[-149,219],[-152,68],[-219,68]],[[-221,-55],[-156,-56],[-157,-206],[-223,-206]]]
const plan=(line:number[][])=>line.map(([u,v])=>map(u,v))

export function airportFront(s:Shed){
  const {b}=s,d=new Pen(b,b.frame(s.st.d).y+GROUND,'day')
  for(const wing of wings){
    const line=d.turn(plan(wing))
    d.prism(line,-1,19,0x56646b,0x9aa4a9)
    line.forEach((a,i)=>{
      const z=line[(i+1)%line.length]
      if(length(a,z)<2)return
      for(const y of [7.6,13.2])d.wall(a,z,y,y+.5,0xdfe3e4,.25)
      d.wall(a,z,17.6,20.4,0xdde1e2,1.1)
    })
    d.lid(line,20.4,0xa7b1b6)
  }
  // Central hall: dark glass below a deep pale eave, and a silver roof that
  // climbs towards its ridge halfway back.
  const face=front.map(([u,v])=>map(u,v)),eave=front.map(([u,v])=>map(u-13,v*1.02)),high=front.map(([u,v])=>map(u+72,v*.98)),back=rear.map(([u,v])=>map(u,v))
  const strip=(line:P[],low:number,top:P[],up:number,color:number,key='paint')=>{
    for(let i=1;i<line.length;i++)b.quad(key,d.at(line[i-1],low),d.at(line[i],low),d.at(top[i],up),d.at(top[i-1],up),color,6)
  }
  strip(face,-1,face,29,0x4b5a62)
  for(const y of [7.6,14.4,20.6,25.4])for(let i=1;i<face.length;i++)d.wall(face[i],face[i-1],y,y+(y===14.4?.9:.35),0xdfe3e4,.3)
  strip(eave,28.6,face,28.2,0xc3c9cc)
  strip(eave,28.6,eave,30.6,0xeceeee)
  strip(eave,30.6,high,37,0xaebbc2)
  // Sides and the slope at the rear, seen from the return track.
  const ends=[[eave[0],high[0],back[back.length-1]],[eave[eave.length-1],high[high.length-1],back[0]]]
  for(const [p,q,r] of ends){
    b.quad('paint',d.at(p,20),d.at(q,20),d.at(q,37),d.at(p,30.6),0x8d999f,6)
    b.quad('paint',d.at(q,20),d.at(r,20),d.at(r,28),d.at(q,37),0x8d999f,6)
  }
  const n=high.length-1,on=(i:number)=>{const e=(1-i/n)*(back.length-1),j=Math.min(back.length-2,Math.floor(e)),k=e-j;return [0,1].map(m=>back[j][m]*(1-k)+back[j+1][m]*k) as P}
  for(let i=0;i<n;i++)b.quad('paint',d.at(high[i],37),d.at(high[i+1],37),d.at(on(i+1),28),d.at(on(i),28),0xa3b0b7,6)
  // Mullions, and white masts that hold the eave.
  for(let i=1;i<face.length;i++){
    const [a,z]=[face[i-1],face[i]],[p,q]=[eave[i-1],eave[i]],m=Math.max(1,Math.round(length(a,z)/12))
    for(let j=0;j<m;j++){
      const k=j/m,x=(u:P,v:P):P=>[u[0]+(v[0]-u[0])*k,u[1]+(v[1]-u[1])*k]
      b.rod('paint',d.at(x(a,z),14),d.at(x(p,q),28.6),.32,0xe8ebeb)
    }
  }
  // The departures road runs along the front, one storey up.
  const near=front.map(([u,v])=>map(u-32,v*1.04)),far=front.map(([u,v])=>map(u-15,v*1.02))
  strip(near,8.2,far,8.2,0x75797a,'cement')
  strip(near,6.9,near,9.2,0xd5d8d7,'base')
  strip(near,6.9,far,6.9,0x8d9191,'base')
  for(let i=1;i<near.length;i++){
    const at=(k:number):P=>[near[i-1][0]+(near[i][0]-near[i-1][0])*k,near[i-1][1]+(near[i][1]-near[i-1][1])*k]
    for(const k of [.25,.75]){const [x,z]=at(k);b.block('base',x,d.y+3.2,z,1.1,8,1.1,0xb9bcba)}
  }
  towers.forEach((tower,i)=>carPark(d,plan(tower),i))
  street(s)
}

/** Three open decks with pinkish grey parapets, cars on the roof deck and a
 *  taller stair block at the corner towards stop 102. */
function carPark(d:Pen,corners:P[],index:number){
  const line=d.turn(corners),rng=random(733+index)
  d.prism(line,-1,.4,0x8f8e8c)
  d.prism(line,.4,9.4,0x24282b,0x8b8c8b)
  line.forEach((a,i)=>{
    const z=line[(i+1)%4]
    for(let f=0;f<4;f++)d.wall(a,z,1.9+f*2.75-(f===3?.15:0),3.35+f*2.75,0xc6bfbe,.25)
    const bays=Math.round(length(a,z)/8.4)
    for(let j=0;j<=bays;j++)d.pane(a,z,Math.max(0,j/bays-.004),Math.min(1,j/bays+.004),.4,9.4,0xb1aba9,j,.3)
  })
  const [u,v]=[[-1,1],[-1,-1]][index],[cu,cv]=index?[-212,-66]:[-208,79]
  const block=(p:number,q:number,l:number,w:number,h:number,color:number)=>
    d.prism(d.turn([map(p-l/2,q-w/2),map(p+l/2,q-w/2),map(p+l/2,q+w/2),map(p-l/2,q+w/2)]),-1,h,color,0xb8b8b6)
  block(cu+u,cv-v*2,20,20,11,0xb4aeae)
  block(cu+4,cv+v*4,9,9,14.4,0xdedcda)
  const cars=[0xe9eaea,0x2b2d31,0xc9ccd0,0x6d7278,0x3d434c,0xf1f1ee]
  const sign=index?-1:1
  for(let i=0;i<46;i++){
    const [x,z]=map(-212+Math.floor(rng()*4)*17+rng(),sign*(96+rng()*112)-(index?-2:0))
    d.b.block('paint',x,d.y+10.15,z,1.75,1.2,4.3,cars[i%6],Math.atan2(-.562,-.827)+Math.PI/2)
  }
}

/** Service road, red cycle lane and trees to the right of the inbound line. */
function street(s:Shed){
  const {b}=s,rng=random(1331),c=b.course
  // Ground height t metres before the stop and v metres to the right of it.
  const foot=(t:number,v:number)=>{
    const d=along(s,t),f=c.frame(d),own=.827*(f.x+46438)-.562*(f.z-13166)
    return f.y+railStreet(c,d,(v-own)*c.dir,GROUND+.8)
  }
  const spot=(t:number,v:number,y:number)=>{const [x,z]=map(-t,v);return new Vector3(x,y,z)}
  // The terrain mesh is coarse, so the ribbon keeps to its highest nearby point.
  const level=(t:number)=>Math.max(...[-6,0,6].flatMap(e=>[2,8,14].map(v=>foot(t+e,v))))+.05
  const lanes:[from:number,to:number,lift:number,color:number][]=[[2.8,8.8,0,0x4c4f52],[8.8,9.1,.12,0xc9c8c3],[9.1,11,.06,0xa9503f],[11,13.8,.06,0xb1aaa0]]
  for(let t=112;t<412;t+=10)for(const [p,q,lift,color] of lanes){
    const y=level(t)+lift,z=level(t+10)+lift
    b.quad('cement',spot(t,p,y),spot(t,q,y),spot(t+10,q,z),spot(t+10,p,z),color,2)
  }
  if(!b.kit.has('Seoul foliage'))return
  for(let t=150;t<405;t+=9+rng()*7){
    const v=17+rng()*4,p=spot(t,v,foot(t,v))
    tree(b,p.x,p.y,p.z,4.6+rng()*2.6,rng,5+rng()*2)
  }
  // Tall umbrella pines in front of the terminal, on both sides of the shell.
  for(const k of [-1,1])for(let i=0;i<18;i++){
    const t=64+rng()*58,v=k*(78+i*6+rng()*5)-6,p=spot(t,v,foot(t,v))
    pine(b,p.x,p.y,p.z,13+rng()*4.5,rng)
  }
}
