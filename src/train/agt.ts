import type { TrainSpec } from './fleet.ts'
import { alloy, chrome, CoachMesh, paint, rubber, sides, trim, type V } from './geometry.ts'

// The running paths and vertical guide faces use the same datum as the track
// in way.ts. These are model clearances in metres, not engineering drawings.
export const pathX=.83, guideX=1.22, guideY=.23
const steel=0x52585a, tread=0x26292c

/** A single steering axle and two transverse guide beams per bogie.
 * VAL has independent hub drives, K-AGT a central drive and an axle casing. */
export function rubberBogie(m:CoachMesh,f:TrainSpec,z:number){
  const val=f.code==='Kj',r=val?.377:.392
  const n=m.distant?8:m.detailed?24:16
  const arm=val?.69:.77,roller=val?.153:.165
  const chassis=val?0x333a3e:0x52575b
  const y=f.floor-.263
  m.box(trim,chassis,[0,y-.111,z],[1.243,.215,1.212])
  if(!val){
    m.rod(trim,steel,[-pathX,r,z],[pathX,r,z],.112,10)
    m.housing(alloy,0x595a58,[0,r,z],[.725,.358,.574],.047)
  }
  for(const d of sides){
    const point=(off:number):V=>[d*(pathX+off),r,z]
    // Rounded shoulders and a recessed stamped rim. The crown of the
    // tyre is tangent to the running surface, with no steel wheel flange.
    m.rod(rubber,tread,point(-.104),point(.104),r,n)
    if(!m.distant){
      m.rod(rubber,0x292b2e,point(.104),point(.142),r,n,r-.041)
      m.rod(rubber,0x1d1f23,point(.142),point(.152),r-.041,n,r-.105)
      for(const u of [-.054,.0,.054])m.rod(rubber,0x0e1012,point(u-.005),point(u+.005),r+.0003,n,r+.0003,false)
    }
    m.rod(alloy,0x878988,point(.101),point(.157),r*.56,n)
    m.rod(trim,chassis,point(.158),point(.171),r*.47,n)
    m.rod(trim,0x7d8181,point(.173),point(.203),r*.255,n)
    // Exposed silver hub and outer tie rod visible below the Sillim skirt.
    // https://www.sillimlrt.com/kr/img/sub04/sub040301_img01.jpg
    if(!val&&!m.distant){
      m.rod(alloy,0xb7b9b7,point(.197),point(.215),r*.41,n)
      m.rod(trim,steel,point(.215),point(.24),r*.224,n)
      for(const end of sides){
        m.rod(trim,steel,[d*1.066,r+.082,z+end*.068],[d*1.068,.331,z+end*.551],.039,8)
        m.rod(alloy,0x94999b,[d*1.062,.331,z+end*.551],[d*1.111,.331,z+end*.551],.063,10)
      }
    }
    if(val)m.rod(trim,steel,point(-.382),point(-.087),.198,12)
    if(m.detailed){
      for(let j=0;j<8;j++){
        const angle=Math.PI*j/4,cy=r+.137*Math.cos(angle),cz=z+.137*Math.sin(angle)
        const x=pathX+(val?.167:.215)
        m.rod(chrome,0xa5a6a9,[d*x,cy,cz],[d*(x+.017),cy,cz],.017,6)
      }
      m.rod(rubber,tread,[d*.494,y-.125,z],[d*.494,y+.044,z],.153,12)
      m.box(trim,steel,[d*.581,r-.066,z],[.118,.094,arm*2])
    }
    const zz=z+arm*d
    m.box(trim,chassis,[0,guideY+.105,zz],[2.158,.109,.188])
    for(const s of sides){
      const x=s*(guideX-roller)
      const joint=(h:number):V=>[x,guideY+h,zz]
      m.rod(rubber,tread,joint(-.061),joint(.061),roller,m.distant?8:16)
      m.rod(alloy,steel,joint(-.086),joint(.169),.074,10)
      if(m.distant)continue
      m.box(trim,0x5a6163,[s*.895,guideY-.078,zz],[.421,.036,.135])
      m.rod(alloy,0x8b8982,joint(.168),joint(.19),.042,7)
      m.rod(trim,steel,[s*.492,r+.081,z+d*.24],[s*.784,guideY+.116,zz],.045,7)
      m.rod(trim,chassis,[s*.747,guideY-.083,zz],[s*.747,guideY+.149,zz],.052,8)
      if(m.detailed)m.tube(rubber,0x282728,[[s*.57,.52,z+d*.36],[s*.739,.531,zz],[s*.93,.447,zz],[x,.389,zz]],.013)
    }
  }
}
export function rubberEquipment(m:CoachMesh,f:TrainSpec){
  const val=f.code==='Kj'
  const x=f.width/2,b=f.floor,axis=f.length/2-(val?2.195:1.755)
  for(const d of sides){
    rubberBogie(m,f,d*axis)
    // Cabinets are confined to the free space between guide beams.
    const packs=val?4:2,step=(axis-1.04)*2/packs
    for(let i=0;i<packs;i++){
      const z=step*(i-(packs-1)*.5)
      m.box(trim,i%2?steel:0x606265,[d*(x-.386),b-.502,z],[.556,.455,step-.038])
      if(m.distant)continue
      m.box(alloy,val?0x777979:0x929490,[d*(x-.093),b-.472,z],[.032,.314,step-.084])
      for(let k=0;k<6;k++)m.box(trim,0x414747,[d*(x-.071),b-.556+k*.035,z],[.016,.019,step*.68])
    }
    const xx=d*(x-.057)
    m.box(val?paint:trim,val?0x2b323a:0x4a4a47,[xx,b-.278,0],[.094,.157,f.length-.857])
    if(val){
      m.housing(paint,0xe4e5e1,[0,f.height-.024,2.57*d],[1.739,.438,4.62],.146)
      for(const s of sides){
        for(const v of sides){
          const z=2.57*d+v*.421
          m.box(trim,0x757f80,[s*.869,f.height+.013,z],[.017,.132,.688])
          if(!m.distant)for(let j=0;j<4;j++)m.box(alloy,0xbcbdba,[s*.88,f.height-.03+j*.029,z],[.011,.013,.692])
        }
      }
    }
  }
}
