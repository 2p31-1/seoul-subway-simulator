import * as T from 'three'
import {type Batch,type Shade,random,tint} from './geometry.ts'
import {hanLayout,hanSiding,onHan} from './han.ts'
import {origin,span} from './catenary.ts'
import {concreteTie} from './ballast.ts'
import {tree} from './seoul-facades.ts'
import {grassClump} from './verge.ts'

// PC ties and rail profiles follow the running track and the KR gallery
// https://www.kr.or.kr/sub/info.do?m=05040301 . The patches of low growth
// between the approaches are visible in vVKWyFbRGKY around 3820 s.
// The temporary stockpile locations, sizes and tie counts are estimates.
const grade=-.52 // shared fill in parallelTracks
const sites:[number,number,'ties'|'rails'|'scrub'][]=[
  [-593,1,'scrub'],[-569,-1,'scrub'],[-536,-1,'ties'],[-519,1,'rails'],
  [-494,-1,'scrub'],[-472,1,'scrub'],[-453,1,'scrub'],[-447,-1,'rails'],
  [-425,1,'ties'],[-414,1,'scrub'],[-405,-1,'scrub'],[-381,1,'scrub'],
  [-355,-1,'scrub'],[-329,1,'scrub'],[-271,-1,'scrub'],[-266,1,'scrub'],
  [-243,-1,'ties'],[-236,1,'scrub'],[-218,1,'rails'],[-192,-1,'scrub'],[-169,1,'scrub']
]

function sleepers(b:Batch,d:number,x:number,seed:()=>number){
  const layers=seed()<.45?3:4
  const pitch=b.frame(d).pitch
  for(let i=0;i<layers;i++){
    const y=grade+i*.244
    // Spacers bear on the thicker shoulders, leaving the recessed
    // centre and the two darker rail seats visible between layers.
    for(const side of [-1,1])b.box('base',d,x+side*.87,y+.032,.105,.064,1.93,0x65503b,0,pitch)
    for(let j=-3;j<=3;j++){
      const u=d+j*.269
      const tx=x+(seed()-.5)*.065
      b.place(concreteTie,'sleeper',u,tx,y+.154,2.47,.18,.26,tint(0xc5bfb3,.78+seed()*.22),0,pitch)
      if(i===layers-1)for(const side of [-1,1])
        b.box('rubber',u,tx+side*.751,y+.25,.28,.012,.173,0x453e36,0,pitch)
    }
  }
  // A pair of dark packing bands around the load.
  for(const side of [-1,1]){
    const tx=x+side*.95,top=layers*.244
    b.box('steel',d,tx,grade+top+.006,.034,.011,1.933,0x52473b,0,pitch)
    for(const end of [-1,1])b.box('steel',d+end*.966,tx,grade+top/2,.034,top,.012,0x52473b)
  }
}

// The spare rails lie in short, straight lengths. Model the web, head
// and foot so the exposed ends do not read as flat brown planks.
const section=new T.Shape([
  [-.075,0],[.075,0],[.075,.013],[.01,.031],[.01,.13],[.035,.138],
  [.035,.172],[-.035,.172],[-.035,.138],[-.01,.13],[-.01,.031],[-.075,.013]
].map(([x,y])=>new T.Vector2(x,y)))
const spare=new T.ExtrudeGeometry(section,{depth:1,bevelEnabled:false}).translate(0,0,-.5)
function rails(b:Batch,d:number,x:number,seed:()=>number){
  const pitch=b.frame(d).pitch
  for(let i=0;i<2;i++){
    const y=grade+i*.26
    for(const delta of [-4,0,4])b.box('base',d+delta,x,y+.044,1.54,.088,.16,0x594130,0,pitch)
    for(let j=-3+i;j<=3-i;j++){
      const offset=x+j*.188
      const u=d+(seed()-.5)*.45
      b.place(spare,'steel',u,offset,y+.088,1,1,10,tint(0x895538,.69+seed()*.48),0,pitch)
      b.box('steel',u,offset,y+.262,.064,.005,10.01,0x998575,0,pitch)
    }
  }
  for(const q of [-3.2,3.2]){
    b.box('steel',d+q,x,grade+.525,1.31,.012,.056,0x433e36)
    for(const s of [-1,1])b.box('steel',d+q,x+s*.65,grade+.304,.014,.44,.056,0x433e36)
  }
}

function shrubs(b:Batch,d:number,x:number,seed:()=>number){
  for(let i=-3;i<=3;i++){
    const u=d+i*.81,v=x+seed()*.85-.425
    const h=.55+seed()*.85
    if(b.kit.has('Seoul foliage')&&seed()<.72){
      const p=b.coord(u,v,grade)
      tree(b,p.x,p.y,p.z,h,seed,h*1.6,true)
    }
    for(let j=0;j<4;j++)grassClump(b,u+seed()-.5,v+seed()-.5,grade,.13+seed()*.31,seed)
  }
}

// Beside the ballpark, long steel sections are stacked across the lot,
// with cable reels on the track side of the access lane.
// https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
// Use the same fixed station coordinates and pad level as the boundary
// wall, independent of which of the six Han tracks the train occupies.
function stores(b:Batch,a:number,z:number){
  const c=b.course,n=c.track.han!.noryangjin
  const owner=n-190*c.dir
  if(owner<a||owner>=z)return
  const y=b.frame(n).y+grade
  const yaw=Math.atan2(-.13045,-.99145)
  const point=(u:number,v:number,h:number)=>new T.Vector3(
    -3233-.99145*u-.13045*v,y+h,5751+.13045*u-.99145*v)
  const box=(u:number,v:number,h:number,w:number,t:number,l:number,color:Shade)=>{
    const p=point(u,v,h)
    b.block('base',p.x,p.y,p.z,w,t,l,color,yaw)
  }
  const seed=random(753),weather=random(754)
  for(const [u,count,rows,color] of [
    [-218,12,3,0x9d4e38],[-211,20,2,0x92918b],[-203,18,3,0xa2a29a],
    [-194,17,2,0x746456],[-170,14,4,0x464341],[-163,13,3,0x4d4338]
  ]){
    const width=count*.344
    for(let k=0;k<rows;k++){
      const h=k*.4
      for(const v of [43,51])box(u,v,h+.04,width+.07,.08,.17,0x806449)
      box(u,47,h+.21,width-.11,.26,11.15,0x4b4741)
      for(let j=0;j<count;j++){
        const x=u+(j-(count-1)*.5)*.344,v=47+(seed()-.5)*.29
        // Exposed flanges catch the light; the recessed web stays in shadow.
        const finish=tint(color,.76+weather()*.36)
        box(x,v,h+.24,.06,.3,11.9,tint(finish,.63))
        for(const top of [.095,.385])box(x,v,h+top,.31,.03,11.9,finish)
      }
    }
  }
  for(const [u,v] of [[-187,41],[-184.6,42],[-183,41],[-181.1,41.6]]){
    const axle=(distance:number)=>point(u+distance,v,.79)
    b.rod('rubber',axle(-.51),axle(.51),.57,0x21262b)
    // Leave narrow dark grooves between the outer turns of cable.
    for(let i=-5;i<=5;i++)b.rod('rubber',axle(i*.09-.038),axle(i*.09+.038),.59,0x343b43)
    for(const side of [-1,1]){
      b.rod('base',axle(.51*side),axle(.61*side),.79,0xbd9259)
      for(const offset of [-.5,-.25,.25,.5]){
        const chord=2*Math.sqrt(.74**2-offset**2)
        box(u+.612*side,v+offset,.79,.008,chord,.017,0x785533)
      }
      b.rod('steel',axle(.61*side),axle(.63*side),.17,0x51493d)
      b.rod('steel',axle(.63*side),axle(.635*side),.085,0x211e1b)
    }
  }
}

export function yardSupplies(b:Batch,a:number,z:number){
  const c=b.course,h=c.track.han
  if(!h)return
  const first=(a-h.noryangjin)*c.dir,last=(z-h.noryangjin)*c.dir
  // Past the station the six independent centre lines converge at
  // different rates. Only stock the open ground on the river side.
  if(Math.min(first,last)>-155||Math.max(first,last)<-610)return
  stores(b,a,z)
  for(const [metres,side,kind] of sites){
    // Tie the site to the station and use a single streaming owner. Shift
    // only enough to clear a portal footing, including on the reverse run.
    const target=h.noryangjin+c.dir*metres
    const phase=target-origin-Math.floor((target-origin)/span)*span
    const d=target+Math.max(7,Math.min(span-7,phase))-phase
    if(d<a||d>=z)continue
    const local=hanLayout(c,d)?.positions
    if(!local)continue
    const seed=random(metres*797+side*317)
    const x=local[side<0?2:3]+side*c.dir*(5.66+seed()*.59)
    const reach=kind==='rails'?5.3:kind==='ties'?1.03:3.9
    let clear=true
    for(const q of [d-reach,d,d+reach]){
      const layout=hanLayout(c,q)
      if(!layout||onHan(c,q)||c.tunnel(q)||Math.abs(q-h.noryangjin)<155||
        [...layout.positions,...hanSiding(c,q)].some(p=>Math.abs(x-p)<4.36))clear=false
    }
    if(!clear)continue
    if(kind==='ties')sleepers(b,d,x,seed)
    else if(kind==='rails')rails(b,d,x,seed)
    else shrubs(b,d,x,seed)
  }
}
