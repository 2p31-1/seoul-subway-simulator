import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {chrome,led,light,mix,paint,rubber,sideAt,sides,trim,type CoachMesh,type Surface,type V} from '../geometry.ts'
import {placard} from '../printing.ts'
import {legend,moulding,windowBand,wiper} from './Km.ts'

// ECOBEE 1001B: bowed full-height windscreen, hooked lamp pockets and
// white cheeks either side of the coupler. Profile estimates from:
// https://cdn.hellodd.com/news/photo/201310/44071_craw1.jpg
// https://pic.pimg.tw/fermat/1558274609-439895403_n.jpg
// https://cdn.ilyoseoul.co.kr/news/photo/201712/215034_151295_2350.jpg
const honey=0xf8ae1d,snow=0xe1e3e2,black=0x11161a

function emblem(m:CoachMesh,P:Surface,x:number,y:number,w:number,c:number){
  if(m.distant&&w<.2)return
  const steps=m.distant?4:10
  for(const d of sides){
    const path:V[]=[]
    for(let j=0;j<=steps;j++){
      const t=j/steps
      path.push(P(x+d*t*w,y+w*(.11-.39*Math.cos(Math.PI*t))))
    }
    m.tube(paint,c,path,w*.068,5)
    m.tube(paint,c,[P(x,y),P(x+d*w*.24,y+w*.23),P(x+d*w*.56,y+w*.36),P(x+d*w*.76,y+w*.36)],w*.056,5)
  }
}

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const S=moulding(m,f,g,[
    [-.225,0,0],[.04,0,0],[.054,.47,0],[.082,.598,0],[.132,.67,0],[.21,.728,0],
    [.444,.76,0],[.735,.724,0],[.744,.721,.639],[.818,.726,.674],[1.31,.728,.687],
    [1.817,.683,.642],[1.938,.666,.612],[1.97,.661,.583],[1.98,.659,0],
    [2.092,.637,0],[2.184,.593,0],[2.25,.509,0],[2.276,0,0]
  ],honey,black,.278,y=>.037*(y-.87)**2+.164*Math.max(0,y-1.06)**2)
  const P=S(.014),h=g.half,b=f.floor,front=-f.length/2
  m.patch(paint,snow,(u,v)=>P((2*u-1)*h,mix(-.225,.004,v)),28,2)
  m.patch(paint,honey,(u,v)=>{
    const x=2*u-1
    return P(x*.888,.222+.024*v+.062*x**6)
  },20,1)
  for(const d of sides){
    // A row of diodes behind each tall, inclined black lens cover.
    const pocket:Surface=(x,y)=>S(.017)(d*x,y)
    m.fill(rubber,black,pocket,[[.685,.062],[.793,.084],[.963,.187],[1.108,.99],
      [1.081,1.19],[.953,.802],[.89,.562],[.783,.295]])
    const beam=(u:number,z:number)=>S(z)(d*(.923+.13*u),.365+.602*u)
    m.rod(trim,0x495157,beam(0,.046),beam(1,.046),.056,9,.039)
    if(m.distant)m.rod(rear?paint:led,rear?0x606a6b:0xfffee7,beam(0,.092),beam(1,.092),.03,6)
    else for(let j=0;j<10;j++){
      const u=j/10
      m.rod(rear?paint:led,rear?0x606a6b:0xfffee7,beam(u,.092),beam(u+.082,.092),.03,6)
    }
    const eye=(z:number)=>S(z)(d*.857,.237)
    m.rod(trim,0x6e757a,eye(.006),eye(.076),.083,14,.072)
    m.rod(rear?led:light,rear?0xff241b:0xfffbd7,eye(.076),eye(.082),.055,14)
    m.tube(rubber,0x090d11,[P(0,.739),P(d*.837,.739),P(d*.89,.816),P(d*.91,1.303),
      P(d*.852,1.81),P(d*.81,1.942),P(d*.767,1.974),P(0,1.974)],.014,6)
    // Return the white moulding back to the suspended magnet beam.
    m.patch(paint,snow,(u,v)=>{
      const x=mix(mix(.451,.331,v),h*(.898+.102*v),u)
      const z=mix(front+.236+.208*u*u,S()(x,-.225)[2],v)
      return [x*d,mix(.152,b-.225,v),z]
    },12,4)
    m.quad(paint,snow,[d*h*.898,.152,front+.444],[d*h,b-.225,front+.36],
      [d*h,b-.225,g.front+.376],[d*h*.898,.152,g.front+.376])
    m.sheet(paint,snow,sideAt(d*(h+.002)),front+.363,b-.225,g.front,b+.004)
    m.patch(paint,black,(u,v)=>{
      const y=mix(.006,.677,v)
      return [d*(h+.002),b+y,mix(S()(h,y)[2],g.front,u)]
    },1,5)
    m.patch(paint,black,(u,v)=>S(.012)(d*h*mix(1,.94+.06*v,u),mix(.006,.677,v)),5,6)
  }
  emblem(m,S(.029),0,.431,.318,0xe8e9de)
  legend(m,S,rear?placard.tailNumber:placard.number,0,.137,.46,.112,true)
  legend(m,S,placard.service,-.372,2.112,.437,.184)
  legend(m,S,placard.destination,.217,2.112,.702,.193)
  wiper(m,S,[-.435,.729],[.087,.799],[.661,.863])
  // A recessed central box spans the gap in the white skirt.
  m.box(rubber,0x14191e,[0,.448,front+.303],[.833,.601,.33])
  m.box(trim,0x353b40,[0,.476,front+.042],[.342,.226,.472])
  m.housing(trim,0x24272b,[0,.469,front-.193],[.417,.261,.129],.041,'z',3)
  m.rod(chrome,0x7f8082,[0,.477,front-.248],[0,.477,front-.299],.072,10)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const side=Math.sign(x),P=sideAt(x+side*.004),b=f.floor
  const door=Math.abs(x)<f.width/2-.02,cab=Math.abs(z0+f.length/2-.48)<.001
  windowBand(m,f,x,z0,z1,black,.676,1.889)
  if(door)return
  m.sheet(paint,snow,P,z0,b-.111,z1,b+.005)
  // Streamlined side window corner dives toward the front skirt.
  if(cab){
    m.patch(paint,black,(u,v)=>P(z0+.86*u,b+mix(.009+.668*(1-(1-u)**2),.677,v)),12,1)
    emblem(m,P,z0+1.1,b+.336,.178,0x414952)
  }
  const end=f.doors.some(d=>Math.abs(z1-d+f.doorWidth/2)<.01)?z1+f.doorWidth:z1
  m.sheet(paint,0x805326,P,z0,b+2.087,end,b+2.112)
  m.sheet(paint,snow,P,z0,b-.217,end,b-.111)
}
