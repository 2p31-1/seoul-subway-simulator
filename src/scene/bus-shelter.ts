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
  const navy='#203c55'
  c.fillStyle=navy;c.fillRect(0,0,48,64)
  c.fillStyle='#ffffff';c.fillRect(11,9,26,25)
  c.fillRect(13,33,5,5);c.fillRect(30,33,5,5)
  c.fillStyle=navy;c.fillRect(13,15,22,11)
  c.fillRect(18,11,12,2);c.fillRect(14,29,4,3);c.fillRect(30,29,4,3)
  text(name,152,17,24,196)
  c.fillStyle='#ffffff';text(id,24,51,14,42)
  const routes=[...blue.split(',').filter(Boolean).map(n=>[n,'#1761b1']),
    ...green.split(',').filter(Boolean).map(n=>[n,'#258843'])]
  const w=Math.min(76,200/Math.max(1,routes.length))
  routes.forEach(([number,color],i)=>{
    const x=152+w*(i-routes.length/2)
    c.fillStyle=color;c.fillRect(x+1,33,w-2,27)
    c.fillStyle='#ffffff';text(number,x+w/2,48,22,w-6)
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
  // Raised roof seams and a folded lip along the street edge.
  for(let i=0;i<4;i++)block(0,.92+.45*i,2.691,span,.045,.027,0xb9bab3)
  block(0,.52,2.636,span,.024,.035,0xc3cbc9)
  for(const d of full?[-2.6,-1.3,1.3,2.6]:[-.65,.65])column(d,back,2.51,.106)
  const seat=full?2.52:1.24
  // Continue the windscreen into the bay beside the poster. A waist rail
  // makes the clear pane visible from both sides of the stop.
  const pane=full?3.81:seat,center=full?0.65:0
  block(center,back,1.06,pane,.033,1.7,0xa7d9e7,'glass')
  block(center,back,.18,pane,.085,.096,steel)
  block(center,back,1.02,pane,.065,.055,steel)
  block(0,back-.21,.392,seat,.36,.06,graphite)
  for(let i=0;i<3;i++)block(0,back-.07-.14*i,.447,seat,.126,.052,i===1?0x985e36:0xad7145)
  for(const d of [-seat*.4,seat*.4])block(d,back-.2,.216,.092,.32,.432,graphite)
  block(0,.621,2.478,seat,.09,.037,0xfff6cd,'strip')
  signs.post(b,key,point(0,back-.05,2.13),front,seat,.424)
  if(!full)return
  // Timetable case and a backlit river skyline on the end wall.
  casePanel(-1.95,back,1.24,1.09,1.95)
  column(2.60,1,2.51,.106)
  block(2.60,1.625,1.28,.125,1.21,2.23,graphite)
  for(const s of [-1,1]){
    block(2.6+s*.074,1.625,1.28,.032,1.074,2.065,0x237989,'light')
    block(2.6+s*.097,1.83,1.88,.018,.34,.34,0xffca62,'light')
    for(const [q,w,h] of [[1.25,.22,.47],[1.46,.14,1.05],[1.68,.23,.65],[1.95,.21,.4]])
      block(2.6+s*.097,q,.75+h/2,.018,w,h,0xaddfd3,'light')
    block(2.6+s*.097,1.625,.57,.018,.96,.09,0x74cbd8,'light')
  }
}
