import type {Batch} from './geometry.ts'
import type {StreetSigns} from './street-finish.ts'
import type {BusStop} from './bus-routes.ts'
import type {Vector3} from 'three'

// One shared StreetSigns atlas entry per stop. No simulated departure
// minutes: only routes recorded at this stop are printed on the sign.
export function drawStop(c:CanvasRenderingContext2D,key:string){
  const [,name,id,blue,green]=key.split('|')
  const text=(s:string,x:number,y:number,h:number,w:number)=>{
    c.font='700 '+h+'px Seoul,"Apple SD Gothic Neo","Noto Sans KR",sans-serif'
    c.fillText(s,x,y,w)
  }
  c.textAlign='center'
  c.textBaseline='middle'
  c.fillStyle='#f8f8f3';c.fillRect(0,0,256,64)
  c.fillStyle='#263f58';c.fillRect(0,0,42,64)
  c.fillStyle='#ffffff';c.fillRect(9,11,24,22)
  c.fillRect(11,32,4,5);c.fillRect(27,32,4,5)
  c.fillStyle='#263f58';c.fillRect(11,15,20,10)
  c.fillRect(12,28,4,3);c.fillRect(26,28,4,3)
  text(name,146,18,24,196)
  c.fillStyle='#ffffff';text(id,24,50,12,32)
  const routes=[...blue.split(',').filter(Boolean).map(n=>[n,'#1761b1']),
    ...green.split(',').filter(Boolean).map(n=>[n,'#258843'])]
  const w=Math.min(68,202/Math.max(1,routes.length))
  routes.forEach(([number,color],i)=>{
    const x=45+w*i
    c.fillStyle=color;c.fillRect(x,34,w-2,27)
    c.fillStyle='#ffffff';text(number,x+w/2-1,49,21,w-5)
  })
}

export type Berth={stop:BusStop,row:number[],sign:number,t:number,span:number}

// Stop locations are survey points. The street centreline and carriageway
// width are estimates, so project to the closest usable curb, not a lane.
export function busBerth(stop:BusStop,rows:number[][]){
  if(stop.type==='중앙차로')return
  let best:Berth|undefined,score=5.5
  for(const row of rows){
    const [x,z,u,v,width,bridge,forward,back,freeway]=row
    if(width<6||bridge||freeway)continue
    const length=Math.hypot(u-x,v-z)
    if(length<3)continue
    const dx=(u-x)/length,dz=(v-z)/length
    const q=(stop.z-z)*dx-(stop.x-x)*dz,sign=q<0?-1:1
    if(sign<0?(!back||row[24]):!forward)continue
    const from=(row[16]||0)*.1,to=length-(row[17]||0)*.1
    const t=(stop.x-x)*dx+(stop.z-z)*dz
    const room=Math.min(t-from,to-t)
    if(room<.92)continue
    const crossing=row[11]&&row[18]?Math.abs(t-row[18]*.1):Infinity
    if(crossing<4)continue
    const error=Math.abs(Math.abs(q)-width/2-1)
    if(error>=score)continue
    // Seoul Standard Design Manual (2010), pp. 28–31 and 36–37.
    // A without the optional module, compact C, or a free-standing sign.
    // Individual roofs are not in the stop register.
    const span=width<10||crossing<10||room<1.65?0:room>=4.15?6.64:1.58
    best={stop,row,sign,t,span}
    score=error
  }
  return best
}

type At=(t:number,q:number,y:number)=>Vector3
const graphite=0x424744,steel=0x777c7b
export function shelter(b:Batch,signs:StreetSigns,berth:Berth,at:At,yaw:number){
  const {stop,t,sign,span,row}=berth
  const edge=row[4]/2
  const ground=at(t,sign*edge,.135).y
  const point=(d:number,q:number,y:number)=>{
    const p=at(t+d*sign,(edge+q)*sign,0)
    p.y=ground+y
    return p
  }
  const block=(d:number,q:number,y:number,l:number,w:number,h:number,color:number,key='base')=>{
    const p=point(d,q,y)
    b.block(key,p.x,p.y,p.z,w,h,l,color,yaw)
  }
  const column=(d:number,q:number,h:number,w:number)=>{
    const base=at(t+d*sign,sign*(edge+q),.135).y-ground-.045
    block(d,q,(base+h)/2,w,w,h-base,graphite,'paint')
    block(d,q,base+.08,w+.07,w+.07,.16,steel)
  }
  const blue=stop.blue.slice(0,stop.green.length?3:4)
  const green=stop.green.slice(0,4-blue.length)
  const key=['stop',stop.name,stop.id,blue.join(','),green.join(',')].join('|')
  const front=yaw+sign*Math.PI/2
  const casePanel=(d:number,q:number,y:number,w:number,h:number)=>{
    block(d,q,y,w+.08,.13,h+.18,graphite)
    block(d,q-.081,y,w,.036,h,0xe1e6df)
    signs.post(b,key,point(d,q-.142,y+h*.397),front,w*.92,h*.175)
    for(let i=0;i<blue.length+green.length;i++){
      const line=y+(.22-i*.178)*h
      block(d+w*.256,q-.109,line,.41*w,.022,.061*h,i<blue.length?0x225aae:0x288844)
      for(let j=0;j<2;j++)block(d,q-.11,line-(.066+.031*j)*h,.88*w,.02,.012*h,steel)
    }
  }
  if(!span){
    column(0,.77,2.68,.105)
    signs.post(b,key,point(0,.69,2.34),front,1.42,.45)
    casePanel(0,.68,1.43,.47,.89)
    return
  }
  const full=span>2,back=2.25
  block(0,1.60,2.63,span,2.1,.1,steel,'paint')
  block(0,.563,2.57,span,.078,.16,graphite)
  block(0,back,2.49,span,.15,.17,graphite)
  for(let i=0;i<=(full?5:1);i++){
    const d=(i-(full?2.5:.5))*1.30
    block(d,1.6,2.51,.065,2.08,.14,graphite)
  }
  for(let i=0;i<8;i++)block(0,.77+.224*i,2.691,span,.055,.027,0xb9bab3)
  for(const d of full?[-2.6,-1.3,1.3,2.6]:[-.65,.65])column(d,back,2.51,.106)
  const seat=full?2.52:1.24
  block(0,back,.99,seat,.033,1.72,0xa7d9e7,'glass')
  block(0,back,.18,seat,.085,.096,steel)
  block(0,back-.21,.435,seat,.42,.076,0x906039)
  for(const d of [-seat*.4,seat*.4])block(d,back-.2,.216,.092,.32,.432,graphite)
  block(0,.621,2.478,seat,.09,.037,0xfff6cd,'strip')
  signs.post(b,key,point(0,back-.05,2.13),front,seat,.424)
  if(!full)return
  // Timetable case and an original illuminated poster on the end wall.
  casePanel(-1.95,back,1.24,1.09,1.95)
  column(2.60,1,2.51,.106)
  block(2.60,1.625,1.28,.125,1.21,2.23,graphite)
  for(const s of [-1,1]){
    block(2.6+s*.074,1.625,1.28,.032,1.074,2.065,0x237989,'light')
    for(let i=0;i<4;i++)block(2.6+s*.098,1.27+.226*i,.82+.17*i,.019,.17,.81+.34*i,
      [0x91ded8,0xffce50,0xec7041,0xadd2c3][i],'light')
  }
}
