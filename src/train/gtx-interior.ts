import type {TrainSpec} from './fleet.ts'
import type {CarSpace} from './shell.ts'
import {CoachMesh,flatAt,gel,light,lining,monitor,paint,rail,rubber,sideAt,sides,sticker,
  type Rect,type UV,type V} from './geometry.ts'
import {screen,placard} from './printing.ts'
import {saloonProfile,maternitySeat} from './saloon-profile.ts'
import {maternityMark} from './saloon-seats.ts'

// Hyundai Rotem passenger hall, wide screens and individually divided seats.
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/11-3.jpg
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/13-3.jpg
// https://commons.wikimedia.org/wiki/File:Inside_of_GTX-A_Car.jpg
const silver=0xb4bdba,ivory=0xe6e2d9,blue=0x7bacc6
const section:UV[]=[[.135,.349],[.601,.349],[.637,.364],[.645,.401],
  [.63,.434],[.611,.442],[.56,.442],[.297,.419],[.263,.427],[.241,.462],
  [.197,.723],[.177,.768],[.159,.776],[.135,.771]]

// Same screen source, no duplicated label or video textures. The LED above
// the gangway gets its own strip at the bottom of the passenger display.
const [u,v,w,h]=screen.travel
const route:Rect=[u,v,w,h*5/6],led:Rect=[u,v+h*5/6,w,h/6]
export function gtxDisplay(m:CoachMesh,f:TrainSpec,s:number,z:number,overDoor:boolean){
  const x=s*(f.width/2-.263),y=f.floor+(overDoor?2.06:2.015)
  const tilt=(depth:number)=>(u:number,v:number):V=>[x-s*(depth+.23*v),y+v,z+u*s]
  m.box(lining,ivory,[x+s*.079,y,z],[.156,.355,overDoor?f.doorWidth+.02:1.05])
  m.sheet(rubber,0x242b36,tilt(.043),-.46,-.161,.46,.161)
  if(!m.distant)m.sticker(monitor,route,tilt(.044),0,0,.878,.292)
  for(const q of sides){
    const back=[tilt(-.042)(-.46,q*.161),tilt(-.042)(.46,q*.161)]
    const face=[tilt(.043)(-.46,q*.161),tilt(.043)(.46,q*.161)]
    m.loft(lining,ivory,back,face)
    m.quad(lining,ivory,tilt(-.042)(q*.46,-.161),tilt(.043)(q*.46,-.161),
      tilt(.043)(q*.46,.161),tilt(-.042)(q*.46,.161))
  }
}

export function gtxEndLed(m:CoachMesh,f:TrainSpec,s:number,z:number){
  m.box(lining,0xa6bcca,[0,f.floor+2.098,z+s*.038],[1.217,.313,.074])
  m.box(rubber,0x313538,[0,f.floor+2.098,z+s*.077],[.901,.149,.009])
  if(m.detailed)m.sticker(monitor,led,flatAt(z+s*.083),0,f.floor+2.1,s*.856,.111)
}

export function gtxSeats(m:CoachMesh,f:TrainSpec,s:number,mid:number,priority:boolean){
  const plan=saloonProfile(f)!,{pitch}=plan,count=priority?3:plan.count
  const width=pitch*count,start=mid-width/2
  const pt=(d:number,y:number,z:number):V=>[s*(f.width/2-d),f.floor+y,z]
  m.box(rail,0x787f83,pt(.354,.282,mid),[.452,.135,width])
  if(!priority)gtxDisplay(m,f,s,mid,false)
  else if(m.detailed)m.sticker(sticker,placard.accessBar,sideAt(s*(f.width/2-.124)),mid,f.floor+1.463,s*.457,.102)
  if(!m.detailed){
    m.box(gel,blue,pt(.383,.399,mid),[.501,.105,width])
    m.box(lining,ivory,pt(.178,.593,mid),[.106,.353,width])
    return
  }
  for(let i=0;i<5;i++)m.box(rubber,0x4c575b,pt(.582,.228+i*.023,mid),[.013,.014,width-.072])
  for(let i=0;i<count;i++){
    const z=start+(i+.5)*pitch
    const pink=!priority&&maternitySeat(plan,s,mid,i)
    const end=i===0||i===count-1
    const color=pink?0xc45d84:priority?plan.priority:plan.seat
    const edge=(q:number)=>section.map(([d,y])=>pt(d,y,z+q*(pitch/2-.003)))
    m.loft(gel,color,edge(-1),edge(1),true)
    for(const q of sides)m.fill(gel,color,(d,y)=>pt(d,y,z+q*(pitch/2-.003)),section)
    const pad=(u:number,v:number)=>pt(.226-.172*v,.642+v,z+s*u)
    m.round(lining,pink?0xffc2d6:priority?0xeb9d5e:end?0xb6c6cc:ivory,pad,0,0,.436,.231,.026)
    if(pink)maternityMark(m,f,s,z)
    if(i===0)continue
    const arm=(d:number,y:number)=>pt(d,y,z-pitch/2)
    m.tube(rail,silver,[arm(.218,.578),arm(.526,.578),arm(.549,.57),arm(.564,.551),arm(.564,.432)],.023,8)
  }
  if(priority)return
  for(const q of sides){
    const at=(d:number,y:number)=>pt(d,y,mid+q*1.5*pitch)
    m.tube(rail,silver,[at(.46,.313),at(.647,.313),at(.686,.348),
      at(.691,1.58),at(.729,1.677),at(.834,1.762),at(.834,1.91)],.016,9)
  }
}

// Hyundai confirms 296 seats, 3–12 protected places per car and a wheelchair
// position by the cab car's third door. The distribution between the inner
// cars is an estimate. All middles keep one common body and three end banks.
// https://tech.hyundai-rotem.com/innovative-gtx-electric-train-technology-offering-passengers-a-safer-and-more-pleasant-travel-experience/
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
export function gtxEndBay(m:CoachMesh,f:TrainSpec,g:CarSpace,car:number){
  const mid=(f.doors[2]+f.doorWidth/2+.088+g.back-.14)/2
  if(car>=2&&car<f.count-2){
    gtxSeats(m,f,-1,mid,true)
    return
  }
  const pt=(d:number,h:number,z:number):V=>[d-g.half,f.floor+h,mid+z]
  const pad=(z:number,h:number)=>pt(.127,h,z)
  m.round(rubber,0x484b4e,pad,0,.537,1.425,.317,.046)
  m.box(gel,0x8db5ca,pt(.147,.537,0),[.04,.269,1.37])
  m.tube(rail,silver,[pt(.116,.751,-.731),pt(.212,.751,-.731),pt(.246,.751,-.694),
    pt(.246,.751,.694),pt(.212,.751,.731),pt(.116,.751,.731)],.016,9)
  m.sticker(sticker,placard.access,sideAt(.126-g.half),mid,f.floor+1.344,-.338,.169)
  m.sticker(sticker,placard.call,sideAt(.126-g.half),mid+.891,f.floor+1.147,-.122,.174)
  m.rod(rail,silver,pt(.116,.945,.891),pt(.156,.945,.891),.046,10)
  m.rod(gel,0xc92e2d,pt(.156,.945,.891),pt(.163,.945,.891),.034,10)
  // Pink accessibility symbol in the lower corner of that bay's plug leaf.
  const sign=(u:number,v:number):V=>[-g.half-.001,f.floor+.179+v,f.doors[2]+.46+u]
  const rose=0xc92877
  m.slide=car===f.count-1?[0,-1]:[-1,0]
  m.tube(paint,rose,Array.from({length:13},(_,n)=>{
    const a=.69+n*.31
    return sign(-.02+.063*Math.cos(a),.063*Math.sin(a))
  }),.007,5)
  m.tube(paint,rose,[sign(-.031,.067),sign(-.015,.007),sign(.041,.007),sign(.062,-.041),sign(.082,-.033)],.009,6)
  m.rod(paint,rose,sign(-.021,.039),sign(.026,.039),.007,6)
  m.round(paint,rose,sign,-.037,.089,.034,.034,.017)
  m.slide=[0,0]
}

// Recessed fire extinguishers and a full-height handrail in the cream
// mouldings beside the doors. Keep the clear width free of projections.
export function gtxVestibule(m:CoachMesh,f:TrainSpec,s:number,z:number,index:number){
  if(m.distant)return
  for(const q of sides){
    const x=s*(f.width/2-.423),cz=z+q*(f.doorWidth/2+.13)
    m.housing(lining,0xc9c7bb,[s*(f.width/2-.263),f.floor+.941,cz],[.322,1.865,.242],.036,'x')
    m.box(lining,ivory,[s*(f.width/2-.265),f.floor+1.797,cz],[.325,.163,.243])
    m.box(rail,silver,[s*(f.width/2-.265),f.floor+.058,cz],[.325,.109,.243])
    if(!m.detailed)continue
    const railAt=(d:number,y:number):V=>[x-s*d,f.floor+y,cz+q*.073]
    m.tube(rail,silver,[railAt(-.005,.355),railAt(.057,.392),railAt(.057,1.5),railAt(-.005,1.536)],.016,9)
    // Four extinguishers per car. Model a pair at each central vestibule.
    // https://youtu.be/OYyCnkGYrw4
    if(index!==1)continue
    const mount=sideAt(x-s*.006)
    m.round(rubber,0x45464b,mount,cz-q*.025,f.floor+.653,.153,.665,.019)
    const can=(y:number):V=>[x-s*.045,f.floor+y,cz-q*.025]
    m.rod(gel,0xbb242c,can(.341),can(.815),.061,10)
    m.box(rail,silver,can(.612),[.132,.036,.137])
    m.box(rubber,0x22242a,can(.838),[.077,.044,.131])
    m.sticker(sticker,placard.call,mount,cz-q*.029,f.floor+1.121,s*.103,.159)
    m.rod(light,0x4ea480,railAt(.001,1.698),railAt(.007,1.698),.006,7)
  }
}
