import type {TrainSpec} from './fleet.ts'
import type {CarSpace} from './shell.ts'
import {
  CoachMesh,doorLamp,flatAt,gel,lining,monitor,rail,rearLamp,rubber,sideAt,sides,sticker,
  upholstery,type Finish,type V,type UV
} from './geometry.ts'
import {placard,screen} from './printing.ts'
import {pan,back} from './cushion-data.ts'
import {hasLongBench,lightRailProfile} from './saloon-profile.ts'

const silver=0xc8cccb,cream=0xe9e7df,brushed:Finish=[.365,.74,.56,2]

// The VAL, EverLine and airport maglev put their active displays on
// the end walls. There is no suspended TV across a light rail car.
export function lightRailDoor(m:CoachMesh,f:TrainSpec,s:number,z:number){
  const x=s*(f.width/2-.172),y=f.floor+2.061
  m.box(lining,cream,[x+s*.025,y,z],[.055,.359,f.doorWidth+.027])
  if(m.distant)return
  const show=/^K[lmn]$/.test(f.code)
  const map=f.code!=='Km'&&(f.code!=='Kn'||s>0)
  const both=show&&map
  if(show){
    const centre=both?z-.374:z
    m.box(rubber,0x31353b,[x,y,centre],[.013,.262,.455])
    m.sticker(monitor,screen.doorLcd,sideAt(x-s*.008),centre,y,s*.431,.242)
  }
  if(map){
    const width=both?.708:1.19,centre=both?z+.224:z
    m.box(rail,silver,[x,y,centre],[.011,width*.198+.016,width+.016])
    m.sticker(sticker,placard.strip,sideAt(x-s*.007),centre,y,s*width,width*.198)
  }
}

export function lightRailEnds(m:CoachMesh,f:TrainSpec,g:CarSpace,reverse:boolean){
  if(!m.detailed)return
  const y=g.ceiling-.184,code=f.code
  const led=code==='Kj'||code==='Kk'||code==='Kn'
  const width=led?(code==='Kk'?1.02:.836):.403
  const height=led?(code==='Kk'?.182:.096):.227
  const rect=code==='Kj'||code==='Kk'?screen.travel:code==='Kn'||code==='Kl'?screen.doorAd:screen.doorLcd
  for(const s of sides){
    const z=s>0?g.cabBack+.085:g.back-.11
    m.box(lining,0xd5d9d3,[0,y,z],[width+.206,.328,.105])
    m.box(rubber,0x202729,[0,y,z+s*.054],[width+.041,height+.035,.015])
    const face=flatAt(z+s*.063)
    m.sticker(monitor,rect,face,0,y,s*width,height)
    if(code==='Kp')for(const d of sides){
      const q=d*(width/2+.044)
      m.fill(reverse?rearLamp:doorLamp,0xe69437,face,[[q,y-.044],[q+d*.036,y],[q,y+.044]])
    }
  }
}

const shell:UV[]=[[.123,.362],[.572,.362],[.603,.375],[.623,.403],
  [.619,.434],[.598,.45],[.538,.452],[.3,.43],[.244,.458],[.212,.57],[.168,.81],[.122,.81]]
// Reference carriages: https://2427junction.com/61a-8y110.jpg,
// 8u109.jpg, 8ui07.jpg, 8gp13.jpg, 8sl08.jpg and 8i111.jpg.
export function lightRailBench(m:CoachMesh,f:TrainSpec,s:number,mid:number){
  const {seat,count,pitch}=lightRailProfile(f.code)!
  const pt=(d:number,y:number,z:number):V=>[s*(f.width/2-d),f.floor+y,z]
  const val=f.code==='Kj',ever=f.code==='Kk',mag=f.code==='Kp'
  if(!hasLongBench(f.code,s,mid)){
    if(val){
      m.housing(gel,seat,pt(.185,.714,mid),[.123,.134,1.482],.046,'x')
      for(const q of sides)m.rod(rail,silver,pt(.236,.402,mid+q*.801),pt(.236,1.72,mid+q*.801),.017)
    }else if(mag){
      // Three double-sided transverse seats facing the ends of the maglev.
      for(const z of [mid-1.18,mid,mid+1.18]){
        m.housing(lining,cream,pt(.452,.193,z),[.631,.37,.861],.112,'y')
        m.housing(upholstery,seat,pt(.452,.406,z),[.66,.105,.904],.103,'y')
        m.housing(upholstery,seat,pt(.447,.658,z),[.583,.486,.149],.056)
      }
    }
    return
  }
  const width=count*pitch,a=mid-width/2,b=mid+width/2
  const rack=f.width/2-.643
  const handrail=Math.min(.571,f.width/2*.455)-.054
  m.box(rail,silver,pt(.356,.312,mid),[.458,.088,width])
  if(!m.detailed){
    m.box(ever?brushed:upholstery,seat,pt(.38,.409,mid),[.467,.102,width])
    m.box(ever?brushed:upholstery,seat,pt(.19,.623,mid),[.134,.406,width])
    return
  }
  m.box(rubber,0x414850,pt(.306,.186,mid),[.341,.234,width-.092])
  for(let k=0;k<6;k++)m.box(rail,silver,pt(.485,.082+k*.031,mid),[.016,.019,width-.101])
  for(let k=0;k<count;k++){
    const z=a+(k+.5)*pitch
    if(ever||val){
      const material=ever?brushed:gel
      const section=(u:number)=>shell.map(([d,y],i)=>pt(d+(i>8?.016*u*u:0),y+(i>4&&i<9?.021*u*u:0),z+u*pitch/2))
      for(let j=-2;j<2;j++)m.loft(material,seat,section(j/2),section((j+1)/2),true)
      if(ever)m.round(brushed,0x9ea6a8,(u,v)=>pt(.201-.184*v,.64+v,z+u),0,0,pitch-.056,.322,.16)
    }else{
      const pink=!mag&&k===(s===1?0:count-1)
      for(const pad of [pan,back])m.upholsteredPad(pad,pink?0xcb4f82:seat,s,f.width/2,f.floor,z-pitch/2,z+pitch/2)
      if(pink)m.sticker(sticker,placard.maternityFloor,(u,v)=>pt(.817+v,.006,z-s*u),0,0,.42,.36)
    }
  }
  for(const q of sides){
    const z=q<0?a:b
    if(!ever&&!val&&!mag){
      m.housing(lining,cream,pt(.356,.358,z+q*.024),[.489,.365,.046],.055)
      m.rod(rail,silver,pt(.119,.726,z),pt(.584,.726,z),.014)
    }
    m.tube(rail,silver,[pt(.12,.674,z),pt(.532,.674,z),pt(.584,.717,z),
      pt(.594,1.462,z),pt(.549,1.657,z),pt(f.width/2-handrail,1.89,z)],.015,8)
  }
  if(!val&&!mag)for(const z of ever?[a+5*pitch,b-5*pitch]:[mid]){
    m.tube(rail,silver,[pt(.499,.319,z),pt(.638,.321,z),[s*rack,f.floor+.371,z],
      [s*rack,f.floor+1.568,z],pt(f.width/2-handrail,1.89,z)],.015)
  }
  if(ever&&s===1)for(const z of [a,mid,b]){
    m.rod(rail,silver,[0,f.floor,z],[0,f.floor+2.212,z],.018,9)
    m.rod(rail,silver,[0,f.floor,z],[0,f.floor+.028,z],.049,10)
  }
}
