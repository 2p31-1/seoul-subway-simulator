import type {TrainSpec} from './fleet'
import {CoachMesh,gel,lining,rail,rubber,frit,light,sideAt,sides,sticker,vinyl,topAt,upholstery,
  type V,type UV} from './geometry'
import {lineFiveBench,lineFiveSeats} from './line5.ts'
import {placard} from './printing'

const ivory=0xecebe5,metal=0xd1d5d3

/** The moulded pan, lumbar curve and upright back form a continuous shell.
 * The softer insert narrows near the top of the back and around the lip. */
export function woojinBench(m:CoachMesh,f:TrainSpec,s:number,a:number,b:number){
  const seats=lineFiveBench(a,b,s)
  if(!seats.length)return
  const mid=(a+b)/2,half=f.width/2,y=f.floor
  const x=(d:number)=>s*(half-d)
  const pt=(d:number,h:number,z:number):V=>[x(d),y+h,z]
  const begin=seats[0].from,end=seats.at(-1)!.to
  m.box(rail,0x909799,pt(.317,.31,mid),[.355,.118,end-begin-.07])
  if(!m.detailed){
    for(const {color,from,to} of seats){
      m.box(lining,color,pt(.396,.402,(from+to)/2),[.452,.088,to-from])
      m.box(lining,color,pt(.171,.601,(from+to)/2),[.083,.412,to-from])
    }
    return
  }
  const section:UV[]=[[.122,.817],[.152,.821],[.169,.805],[.18,.756],[.194,.643],
    [.206,.542],[.227,.489],[.253,.467],[.298,.45],[.394,.443],[.532,.449],
    [.595,.456],[.628,.449],[.641,.427],[.637,.394],[.62,.372]]
  const width=end-begin
  m.box(rubber,0x30343a,pt(.5,.302,mid),[.018,.107,width-.135])
  for(let i=0;i<5;i++)m.box(rail,0xc1c4c1,pt(.511,.259+i*.021,mid),[.013,.009,width-.135])
  for(let i=0;i<=seats.length;i++)m.box(rail,0xadb4b2,pt(.512,.297,begin+.071+(width-.142)*i/seats.length),[.018,.121,.024])
  for(const seat of seats){
    const c=(seat.from+seat.to)/2,pitch=seat.to-seat.from
    const curve=(t:number,base=false)=>section.map(([d,h],j):V=>{
      const margin=j<4?.012*(4-j):j>=12?.008*(j-12):0
      const rise=base?0:.007+.011*t**4
      return pt(d+(j<8?rise:0),h+(j>=7&&j<13?rise:0),c+t*(base?pitch/2-.002:pitch*.454-margin))
    })
    const shell=(v:number)=>[...curve(v,true),pt(.12,.371,c+v*(pitch/2-.002))]
    m.loft(lining,ivory,shell(-1),shell(1),true)
    for(const q of sides)m.loft(lining,ivory,curve(q,true),curve(q))
    for(let j=0;j<6;j++)m.loft(gel,seat.color,curve(-1+j/3),curve(-1+(j+1)/3))
    if(seat.color===lineFiveSeats.pregnant){
      m.housing(rail,0xb7b9b5,pt(.123,1.032,c),[.014,.366,.361],.02,'x')
      m.sticker(sticker,placard.ad5,sideAt(x(.132)),c,y+1.032,s*.311,.307)
      m.sticker(sticker,placard.maternityFloor,(u,v)=>[s*(half-.828-v),y+.007,c-s*u],0,0,.432,.362)
    }
  }
  if(seats.length===6){
    m.tube(rail,metal,[pt(.147,.787,mid),pt(.176,.468,mid),pt(.288,.402,mid),
      pt(.623,.394,mid),pt(.697,.431,mid),pt(.721,.508,mid),pt(.721,1.891,mid)],.018,10)
    m.rod(rail,metal,pt(.721,1.89,mid),pt(half-.517,1.89,mid),.017,9)
  }
  for(const q of sides){
    const z=q<0?begin-.015:end+.015
    const wall:UV[]=[[.119,.816],[.235,.815],[.265,.772],[.285,.669],
      [.348,.607],[.574,.558],[.674,.551],[.684,.511],[.684,.307],[.119,.307]]
    const rim=(dz:number)=>wall.map(([d,h])=>pt(d,h,z+dz))
    m.loft(lining,ivory,rim(-.014),rim(.014),true)
    for(const t of sides)m.fill(lining,ivory,(d,h)=>pt(d,h,z+t*.014),wall)
    m.tube(rail,metal,rim(0),.009,6,true)
    m.box(lining,0xffc848,pt(.687,.423,z),[.014,.214,.031])
    m.quad(frit,0xa8cad1,pt(.136,.79,z),pt(.664,.526,z),pt(.664,1.253,z),pt(.136,1.253,z))
    m.tube(rail,metal,[pt(.118,1.278,z),pt(.65,1.278,z),pt(.687,1.244,z),pt(.687,.527,z)],.017,9)
    m.rod(rail,metal,pt(.687,1.244,z),pt(.687,1.891,z),.017,9)
    m.rod(rail,metal,pt(.687,1.89,z),pt(half-.517,1.89,z),.015,9)
    if(seats.length===6){
      m.housing(lining,0xc6c9c8,pt(.124,1.545,z-q*.212),[.014,.303,.38],.014,'x')
      m.housing(lining,0xe1e4e6,pt(.133,1.545,z-q*.212),[.009,.275,.347],.008,'x')
    }
  }
  m.box(lining,0xe2e3e1,pt(.123,1.967,mid),[.018,.383,b-a])
  m.box(rail,0xb8bfbb,pt(.136,1.77,mid),[.025,.011,b-a])
  if(seats.length===6){
    m.housing(lining,ivory,pt(.202,1.973,mid),[.141,.287,.604],.063,'x')
    m.housing(light,0x507ac8,pt(.274,1.983,mid),[.012,.104,.429],.047,'x')
    m.housing(lining,ivory,pt(.284,1.983,mid),[.012,.082,.427],.041,'x')
  }
}

export function chargingBay(m:CoachMesh,f:TrainSpec,s:number,z:number){
  const x=(depth:number)=>s*(f.width/2-depth),b=f.floor
  m.housing(lining,ivory,[x(.219),b+.745,z],[.214,.105,.773],.038,'x')
  m.housing(upholstery,0x534892,[x(.341),b+.657,z],[.076,.275,.773],.052,'x')
  if(!m.detailed)return
  for(const q of sides){
    m.box(rubber,0x151820,[x(.215),b+.801,z+q*.11],[.131,.006,.199])
    m.rod(rail,metal,[x(.245),b+.798,z+q*.342],[x(.245),b+.882,z+q*.342],.014)
  }
  m.rod(rail,metal,[x(.245),b+.882,z-.342],[x(.245),b+.882,z+.342],.014)
  m.sticker(sticker,placard.access,sideAt(x(.131)),z,b+.974,s*.274,.173)
  m.sheet(vinyl,0x777e80,topAt(b+.004),x(.35),z-.65,x(1.01),z+.65)
}
